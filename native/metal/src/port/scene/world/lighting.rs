//! The lighting half of `RailWorld`: lamps, sky, fog and grading.
use super::view::{Motion, View};
use crate::scene::mountain_tunnel::without_lamps;
use crate::material::WEB_LOOK;
use crate::course::{Course, Platform};
use crate::js::{self, PI};
use crate::lines::{mix, smoothstep};
use crate::scene::concourse::{along_hall, station_hall, within_hall};
use crate::scene::gwangmyeong::gwangmyeong_layout;
use crate::scene::materials::{LightMode, afterglow_lost, blue_hour, into_night};
use crate::scene::traffic::Beam;
use crate::scene::way::{gap_at, is_tube};
use crate::geom::{Color, Vector3, rgb, v3};
use std::sync::LazyLock;

struct Palette {
    sky_blue: Color,
    night: Color,
    dusk: Color,
    dark: Color,
    inside: Color,
    sunlit: Color,
    sunset: Color,
    moonlit: Color,
    overhead: Color,
    sky_light: Color,
    ground_light: Color,
    pale_floor: Color,
    headlight: Color,
    foglight: Color,
    lamp: Color,
    bounce: Color,
    beam: Color,
    tube: Color,
    /// The warmer of the two is Tokyo's.
    platform: [Color; 2],
    /// Seoul's platform tubes are all daylight white.
    daylight: Color,
}
/// How thick the air of the tunnels is, and how much of that goes in a station.
/// Cab footage of lines 2, 4, 9, the Sillim Line and GTX-A shows the row of
/// wall lamps running on to the vanishing point (gPu-4oOsXZc 756 s, te6Zs1Dt26g
/// 516 s, SkpbnbSmwIE 108 s), with the walls between them fading slowly. The old
/// value left 5 % of anything 100 m ahead, this one 82 %, and 4 % at 400 m.
/// Estimates. `stream.rs` builds the track as far as this lets one see.
const TUNNEL_AIR: [f64; 2] = if WEB_LOOK { [0.0175, 0.0057] } else { [0.0045, 0.0012] };

static PALETTE: LazyLock<Palette> = LazyLock::new(|| {
    let hex = |c: u32| *Color::default().set_hex(c.into());
    Palette {
        sky_blue: hex(0x91b2ca),
        night: hex(0x17283c),
        dusk: hex(0xb38f88),
        dark: hex(0x060910),
        inside: hex(0x101a23),
        sunlit: hex(0xfff4e5),
        sunset: hex(0xffc8a0),
        moonlit: hex(0x94b6ef),
        overhead: hex(0xf2f8ff),
        sky_light: hex(0xe1edff),
        ground_light: hex(0x887568),
        pale_floor: hex(if WEB_LOOK { 0xa8a7a3 } else { 0xcdc9c1 }),
        headlight: hex(0xe5ebff),
        foglight: hex(0xffd48b),
        lamp: hex(0xfff4dd),
        bounce: hex(0xd4edff),
        beam: hex(0xfff3d8),
        tube: hex(0xbbd5ff),
        platform: [hex(0xffedcb), hex(0xecf5ff)],
        daylight: hex(0xf6f7fb),
    }
});

/// 장면에서 해가 있는 쪽. x는 동쪽, z는 남쪽이다. 낮 하늘 사진(kloofendal_38d)에서 가장 밝은 곳의 높이 38도와
/// 가로 0.600에서 셈했고, 그림에서도 하늘의 해가 이쪽에 보인다. 해 질 녘 하늘의 밝은 쪽도 2도 안에서 같다.
/// 웹에서는 빛이 북서쪽에서 와, 하늘의 해와 그림자가 거의 반대쪽이었다.
pub const SUNWARD: [f64; 3] = [0.6375, 0.6157, 0.4632];
/// 저녁의 빛이 오는 높이(도). 저녁의 해는 6도 밑에 있지만 그대로 쓰면 그림자 지도가 모자란다. 10도에서 그림자는
/// 높이의 5.7배이고, 지도의 해 쪽 끝에서도 50 m 높이의 건물까지 그림자를 던진다. 5도에서는 25 m뿐이다.
const LOW_SUN: f64 = 10.;
/// 설정에서 저녁을 고르면 시각이 없으므로 해가 뜬 저녁의 가운데로 본다(어림).
pub const CHOSEN_SUN: f64 = 3.;
/// 땅이 잃은 햇빛 가운데 하늘빛으로 돌려주는 몫. 해가 진 뒤의 하늘 그림이 트인 땅에 주는 빛을 셈하면 0.97이다.
/// 하늘의 1할쯤은 둘레의 건물과 나무에 가린다고 보았다(어림).
const SKY_SHARE: f64 = 0.68;

/// The one hemisphere light.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ambient {
    pub sky: Color,
    pub ground: Color,
    pub intensity: f64,
}
/// The one directional light. Its shadow covers a square of `2 * extent`,
/// from 1 to `far` metres.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sun {
    pub color: Color,
    pub intensity: f64,
    pub position: Vector3,
    pub target: Vector3,
    pub extent: f64,
    pub far: f64,
    pub bias: f64,
    pub normal_bias: f64,
    pub radius: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {
    pub color: Color,
    pub intensity: f64,
    pub position: Vector3,
    pub target: Vector3,
    pub distance: f64,
    pub angle: f64,
    pub penumbra: f64,
    pub decay: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Point {
    pub color: Color,
    pub intensity: f64,
    pub position: Vector3,
    pub distance: f64,
    pub decay: f64,
}
/// `FogExp2`
#[derive(Clone, Copy, Debug, Default)]
pub struct Fog {
    pub color: Color,
    pub density: f64,
}
/// The panoramas behind the scene.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Backdrop {
    /// A plain dark colour.
    #[default]
    None,
    Day,
    /// A clear sky just after sunset.
    Dusk,
    Dark,
}
/// Where reflections come from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Reflection {
    /// The panorama of a lit station hall.
    #[default]
    Hall,
    /// The panorama of a clear day.
    Day,
    /// The panorama of a clear sky just after sunset.
    Dusk,
    /// 저녁의 하늘과, `day`면 낮의 하늘, 아니면 역 안의 파노라마. `weight`는 뒤의 것의 몫이다.
    Turning { day: bool, weight: f64 },
    /// A probe taken in station `index`, over the hall panorama turned by
    /// `yaw`. `weight` is the share of the probe.
    Probe { index: usize, weight: f64, yaw: f64 },
}

/// 밤에 지붕 없는 곳의 것이 `reflection` 대신 받는 빛. 역과 차와 사람은 전처럼 등이 있는 파노라마를 비춘다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Open {
    pub reflection: Reflection,
    pub intensity: f64,
    /// 도시의 불빛. `ambient`에 더한다.
    pub glow: Color,
    /// 불 켜진 역에 든 열차의 겉이 `glow` 대신 받는 빛. 역 안의 것이 받는 밝기와 같다.
    pub lit: Color,
}
/// 도시의 밤하늘. 그림은 해가 진 하늘을 그대로 쓰고 세기만 낮춘다. 지붕은 저녁 8시의 0.55배로 밝고, 비치는 하늘은
/// 저녁보다 어둡다. 불빛의 색은 나트륨등과 흰 등의 사이로 잡았다. 모두 셈으로 정한 추정이다.
const CITY_SKY: f64 = 0.12;
const CITY_GLOW: Color = rgb(0.174, 0.146, 0.111);
/// 굴 어귀에서 `Hall`이 위를 보는 면에 주던 빛 가운데 `CITY_SKY`를 뺀 나머지. 파노라마에서 쟀다.
const MOUTH_GLOW: Color = rgb(0.744, 0.639, 0.405);
/// 굴에서 떨어진 곳에서 `Hall`이 주는 빛의 나머지. 그곳의 세기는 어귀의 1.05배이고, 여기서는 `CITY_SKY`를 뺀
/// `MOUTH_GLOW`의 1.04배다.
const LIT_GLOW: Color = rgb(0.774, 0.665, 0.421);
/// 굴을 막 나온 눈의 `outside`.
const MOUTH: f64 = 0.54;
/// 굴에서 나오며 밤의 빛으로 서서히 옮긴다. 어귀에서는 굴속에서 보던 밝기와 같다.
fn city_night(outside: f64) -> Open {
    let mut glow = MOUTH_GLOW;
    glow.lerp(CITY_GLOW, smoothstep(MOUTH, 1., outside));
    Open { reflection: Reflection::Dusk, intensity: CITY_SKY, glow, lit: LIT_GLOW }
}

/// Everything the renderer needs to light one frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lighting {
    pub ambient: Ambient,
    pub sun: Sun,
    /// The headlight, which casts a shadow, and its wide lower cone.
    pub lamp: Spot,
    pub fill: Spot,
    pub dots: [Point; 4],
    pub bounce: Point,
    /// The headlight of the train from the other direction. Always there, at
    /// zero power without a train, so that the number of lights is fixed.
    pub beam: Spot,
    pub fog: Fog,
    pub backdrop: Backdrop,
    pub backdrop_color: Color,
    pub backdrop_intensity: f64,
    /// `backdrop`에만 곱하는 색. `second`에는 곱하지 않는다.
    pub backdrop_tint: Color,
    /// `backdrop`이 제 색을 잃고 `backdrop_tint`의 색만 남은 몫. 지평선과 그 위의 것이고, 밝기는 그대로다.
    pub backdrop_fade: [f64; 2],
    /// 낮과 저녁, 저녁과 밤 사이에서 `backdrop` 위에 더하는 하늘과 그 세기.
    pub second: Option<(Backdrop, f64)>,
    pub reflection: Reflection,
    pub reflection_intensity: f64,
    /// 해가 진 뒤에만 있다. 없으면 모두 `reflection`을 비춘다.
    pub open: Option<Open>,
    /// The same before a station is mixed in, as it is while the probe of
    /// the station is taken.
    pub probe_intensity: f64,
    pub reflection_yaw: f64,
    pub exposure: f64,
    /// 저녁의 빛에 남은 낮의 몫. 지붕 없는 곳에서만 있다.
    pub left: f64,
    pub daylight: f64,
    /// How far the picture takes the contrast of a camera out of doors.
    pub contrast: f64,
    /// Shares of open sky and station hall at the eye.
    pub outside: f64,
    pub station: f64,
    /// Colour of the hall glazing at Gwangmyeong, when that is near.
    pub glazing: Option<Color>,
}

/// Stations above the ground whose platforms are closed in by a ceiling and
/// walls. Their own fittings light them, day and night, and no sun falls in.
/// Line 2 at Hanyang University lies under a slab along Wangsimni-ro.
pub fn enclosed(c: &Course, st: &Platform) -> bool {
    c.line.code == "K2" && st.stop.code == "209"
}
/// How far the eye is inside the ticket hall of a station, 0 to 1. The track
/// may lie in the open while the hall is below the street.
fn in_hall(c: &Course, view: &View) -> f64 {
    if !view.flying() {
        return 0.;
    }
    let st = c.nearest(view.eye_distance);
    within_hall(c, st, view.eye.position, view.eye_distance)
}
/// How far the eye is inside a closed station above the ground, or inside a
/// ticket hall, 0 to 1.
fn indoors(c: &Course, view: &View) -> f64 {
    let hall = in_hall(c, view);
    if hall > 0. {
        return hall;
    }
    let st = c.nearest(view.eye_distance);
    let airborne = view.flying() && view.flight.sky || view.outlook.is_some_and(|o| o.sky);
    if airborne || !enclosed(c, st) {
        return 0.;
    }
    1. - smoothstep(-9., 9., st.away(view.eye_distance))
}

/// Where the line enters or leaves the ground, and which way is out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Portal {
    pub at: f64,
    pub out: f64,
}
pub fn portals(course: &Course) -> Vec<Portal> {
    let zones = &course.track.zones;
    zones
        .windows(2)
        .filter(|z| z[0][1] != z[1][1])
        .map(|z| Portal { at: z[1][0], out: if z[1][1] != 0. { -1. } else { 1. } })
        .collect()
}

/// Where the lamps along the line are counted from. Before the seam of Line 2
/// they are those of the next lap, or they would jump while the train stands
/// there: a lap is no whole number of their spacing.
fn first_lamp(c: &Course, d: f64) -> f64 {
    // The last station with a train in it.
    let round = c.closed_circuit() && d > c.length - 130.;
    1.25 + if round { c.length } else { 0. }
}

/// The lamps the driver has switched on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lamps {
    pub headlight: bool,
    pub foglight: bool,
}

/// `lights` up to the weather, which the caller applies next, followed by
/// [`Lighting::reflect_station`]. `left`는 `daylight_left`이고 저녁에만 쓴다.
#[allow(clippy::too_many_arguments)]
pub fn lights(c: &Course, portals: &[Portal], view: &View, sim: &Motion, lamps: Lamps, floor: f64, day: LightMode, left: f64) -> Lighting {
    let palette = &*PALETTE;
    let seoul = c.line.code.starts_with('K');
    // 첫 차의 앞머리. 굽은 곳에서는 선형의 거리와 레일의 길이가 달라, 거리로 더하면 등이 몇 m 뒤의 차 안에 들어가
    // 운전실의 창틀을 비춘다.
    let head = c.shift(sim.position, c.half_train);
    let camd = view.eye_distance;
    let s = c.nearest(camd);
    let pt = c.frame(camd);
    // The eye may be above the ground although the track is not.
    let surfaced = view.outlook.is_some_and(|o| o.sky) && view.wreck.as_ref().is_some_and(|w| w.closed);
    let airborne = view.flying() && view.flight.sky || surfaced;
    let underground = if view.flying() || surfaced { !airborne } else { c.tunnel(camd) };
    let hall = (s.stop.code == "P144-1").then(|| gwangmyeong_layout(s.d, c.dir));
    let atrium = match &hall {
        Some(hall) if !airborne => {
            smoothstep(hall.start - 10., hall.start + 16., camd) * (1. - smoothstep(hall.end - 16., hall.end + 10., camd))
        }
        _ => 0.,
    };
    // Between the glass front of the hall and the tunnels there is no roof.
    let open = match &hall {
        Some(hall) => atrium * smoothstep(145., 163., (camd - hall.center).abs()),
        None => 0.,
    };
    let south = (camd - s.d) * c.dir;
    let roof = if !airborne && s.stop.name == "용산" {
        let reach = if c.track.han.is_none() {
            134.
        } else if south > 0. {
            177.8
        } else {
            174.
        };
        1. - smoothstep(-10., 5., south.abs() - reach)
    } else {
        0.
    };
    // Halls reach far past the short platforms of the light lines.
    let inside = if view.flying() { within_hall(c, s, view.eye.position, camd) } else { 0. };
    // Inside a hall above the ground the lamps count, not the sun, as they do in
    // the halls below it.
    let room = if airborne { inside } else { 0. };
    let station = if airborne {
        room
    } else {
        js::max(js::max(js::max(atrium, roof), inside), 1. - smoothstep(-2., 19., s.away(camd)))
    };
    let (night, dusk) = (day == LightMode::Night, day == LightMode::Dusk);
    let pick = |at_night: f64, at_dusk: f64, by_day: f64| {
        if night {
            at_night
        } else if dusk {
            at_dusk
        } else {
            by_day
        }
    };
    let sun = pick(0.028, 0.42, 1.);
    let glazing = hall
        .is_some()
        .then(|| *Color::default().set_rgb(0.012 + 0.98 * sun, 0.024 + 0.98 * sun, 0.056 + 0.94 * sun));

    // Camera-relative grading also follows a rear passenger still in the
    // tunnel when the cab has already emerged. The sky can be visible long
    // before direct sun reaches the current eye position.
    let mut outside = if underground { 0. } else { 1. };
    let mut sky = outside;
    if !airborne {
        for gate in portals {
            let ray = (camd - gate.at) * gate.out;
            if ray.abs() < 28. {
                outside = smoothstep(-19., 17., ray);
            }
            if underground && ray <= 1. {
                sky = js::max(sky, smoothstep(-210., -42., ray));
            }
        }
    }
    if let Some(hall) = hall.filter(|_| !airborne) {
        outside = js::max(outside, open);
        sky = js::max(sky, smoothstep(-210., -42., js::min(camd - hall.start, hall.end - camd)));
    }
    // The far bank and the sky stay as bright as they look through the windows.
    let closed = indoors(c, view);
    outside *= 1. - 0.9 * closed;
    let backdrop = if sky <= 0. {
        Backdrop::None
    } else if day == LightMode::Day {
        Backdrop::Day
    } else if dusk && !WEB_LOOK {
        Backdrop::Dusk
    } else {
        Backdrop::Dark
    };
    let surface = seoul && (!underground || open > 0.5);
    let surface = seoul && !underground && closed < 0.5;
    // 저녁의 값을 해의 높이만큼 낮의 값 쪽에 둔다. 굴속과 역 안에서는 0이라 전과 같고, 굴 어귀에서는
    // `lower_sun`처럼 밖으로 나오며 서서히 는다.
    let left = if dusk && surface && !WEB_LOOK { left * smoothstep(0.55, 1., outside) } else { 0. };
    let pick = |at_night: f64, at_dusk: f64, by_day: f64| pick(at_night, mix(at_dusk, by_day, left), by_day);
    let sun = pick(0.028, 0.42, 1.);
    let mut backdrop_intensity = pick(0.022, 0.72, 0.64) * sky;
    let reflection = match day {
        LightMode::Dusk if surface && !WEB_LOOK => Reflection::Dusk,
        LightMode::Day | LightMode::Dusk if surface => Reflection::Day,
        _ => Reflection::Hall,
    };
    let exterior_light = (outside + 0.52 * atrium * (1. - open)) * sun;
    // Overhead station fixtures illuminate the platform, not the whole city.
    // Only the enclosed part of the camera's portal blend needs global fill.
    let interior = station * if seoul { 1. - outside } else { 1. };
    // Rows of ceiling fittings light a Seoul platform from straight above, and
    // pale stone floors return the light to the ceiling. A slanted key light
    // would lay sun-like column shadows across the floor.
    let korea = c.line.code.starts_with('K');
    let fittings = if korea { interior } else { 0. };
    // Photographs of Gangnam, Hongik University, Sadang and Sindorim show the
    // walls and the white ceilings as bright as the floor or brighter. Tubes
    // light in all directions, so most of their light is counted as scattered.
    let (scattered, overhead) = if WEB_LOOK { (0.95, 0.86) } else { (1.45, 0.3) };
    // In 40 photographs of ticket halls the ceiling is a little darker than the
    // floor (medians 0.49 and 0.53). The hall is wide and its fittings shine down,
    // so less light comes back up than on a platform.
    let returned = if WEB_LOOK || !korea { 0. } else { 0.38 * inside };
    // The sun stands at 38 degrees, where the picture of the sky has it, so the ground takes a
    // fifth less of its light than from the higher sun of the web. Part of that comes back from
    // the sun and part from the sky. 287 frames filmed from the fronts of trains by day have
    // medians of 47, 117 and 183 at a tenth, half and three quarters; this gave 39, 108 and 172.
    let (high, wide) =
        if surface && day == LightMode::Day && !WEB_LOOK { (1.12, 1.16) } else { (mix(1., 1.12, left), mix(1., 1.16, left)) };
    let ambient = Ambient {
        sky: palette.sky_light,
        ground: *palette.ground_light.clone().lerp(palette.pale_floor, js::max(fittings, room)).multiply_scalar(1. - returned),
        intensity: mix(
            0.091 + mix(0.58, scattered, fittings) * interior + if surface { 1.15 * wide } else { 0.99 } * exterior_light * (1. - 0.44 * roof),
            1.25,
            room,
        ),
    };

    // Keep the shadow receiver in front of the eye, including when looking
    // out of the side windows. Preserve the tighter frustum underground.
    let aim = view.eye.direction();
    let (dx, dz, scale) =
        if surface { (pt.x + aim.x * 19., pt.z + aim.z * 19., 2.7) } else { (pt.x + 0., pt.z + 0., 1.) };
    let sunlight = if dusk {
        palette.sunset
    } else if night {
        palette.moonlit
    } else {
        palette.sunlit
    };
    let slant = mix(12., 2.6, fittings) * scale;
    let direct = Sun {
        color: *palette.overhead.clone().lerp(sunlight, outside),
        intensity: (0.05 + mix(1.42, overhead, fittings) * interior + if surface { 1.97 * high } else { 2.46 } * exterior_light) * (1. - 0.94 * roof),
        position: if surface && !WEB_LOOK {
            // 그림자 지도의 깊이가 그대로 맞게 웹의 빛과 같은 거리에 둔다.
            let far = js::hypot(&[slant, 22. * scale, slant]);
            v3(dx + SUNWARD[0] * far, pt.y + SUNWARD[1] * far, dz + SUNWARD[2] * far)
        } else {
            v3(dx - slant, pt.y + 22. * scale, dz - slant)
        },
        target: v3(dx, pt.y, dz),
        extent: if surface { 38. } else { 16. },
        far: if surface { 166. } else { 64. },
        bias: if surface { -0.00009 } else { -0.00027 },
        normal_bias: 0.014,
        radius: if surface { 2.4 } else { 4.2 },
    };

    let aimed = |start: f64, end: f64, sy: f64, ey: f64| {
        let (a, b) = (c.frame(start), c.frame(end));
        (v3(a.x, a.y + sy, a.z), v3(b.x, b.y + ey, b.z))
    };
    let Lamps { headlight, foglight } = lamps;
    // Nothing returns the light of a beam in the open at night.
    let open = if night && !WEB_LOOK { outside } else { 0. };
    let (position, target) = aimed(head + 0.33, head + 29., 2.6, mix(1.35, 0.6, open));
    // In a tunnel the beam of the real trains still shows the walls far ahead. It is
    // as strong as before 8 m from the lamp and twice as strong at 100 m. In the
    // open nothing returns the light. With the tunnel's value the masts and screen
    // doors 20 to 100 m ahead burnt out to one white glow in the middle of the
    // windscreen. In night footage from the front of Incheon Line 2 (CzhLxpfevx8, 762
    // to 861 s) the near railing reads 166 to 196 of 255, the slab 121 to 171, and the
    // far railing fades into the dark. The strength, the narrower cone and its lower
    // aim are fitted to that by calculation: a zinc mast 15 m ahead near 200, one
    // 45 m ahead near 100. Estimates.
    let decay = if WEB_LOOK { 1.23 } else { mix(0.95, 1.6, open) };
    let reach = js::pow(8., decay - 1.23);
    let lamp = Spot {
        color: palette.lamp,
        intensity: if headlight { mix(reach * mix(132. - 74. * station, if night { 124. } else { 8. }, outside), 40., open) } else { 0. },
        position,
        target,
        // The cone is cut off where little of it is left.
        distance: if WEB_LOOK { 147. } else { 260. },
        angle: mix(0.38, 0.36, open),
        penumbra: mix(0.64, 0.85, open),
        decay,
    };
    // Reuse the lower, wider cone for warm, short-range fog illumination.
    // Keeping the number of lights constant avoids a shader rebuild. In the open at
    // night it falls on the track from higher up, or the sleepers, which it only
    // grazes, would be black before the masts beside them are no longer white.
    // 침목이 받는 빛은 10 m 앞에서 가장 세고 20 m에서 그 4분의 1, 40 m에서 30분의 1이다. 인천 2호선의 같은 영상에서
    // 가까운 바닥이 121~171로 보이는 데에 셈으로 맞췄다. 12 m 앞을 내려다보므로 30 m 너머의 전철주는 3 m 높이에서 더 밝아지지 않는다. 추정이다.
    let low = if foglight { 0. } else { open };
    let (position, target) = aimed(head + 0.53, head + 12., mix(1.37, 4.6, low), mix(0.67, 0., low));
    let fill = Spot {
        color: if foglight { palette.foglight } else { palette.headlight },
        intensity: if headlight { mix(63. - 26. * station, if night { mix(20., 36., low) } else { 4. }, outside) } else { 0. }
            + if foglight { 94. } else { 0. },
        position,
        target,
        distance: if foglight { 37. } else { 78. },
        angle: if foglight { 1.04 } else { mix(0.72, 0.37, low) },
        penumbra: mix(0.86, 0.9, low),
        decay: mix(1.48, 1., low),
    };
    // Recycle a fitting only where its falloff is zero on BOTH ends.
    let origin = first_lamp(c, camd);
    let m = ((camd - origin) / 7.5).floor();
    let dots = std::array::from_fn(|i| {
        let n = m + i as f64 - 1.;
        let dist = n * 7.5 + origin;
        let at = c.nearest(dist);
        let in_station = at.away(dist) < 0. || !airborne && inside > 0. && along_hall(c, at, dist);
        let even = n % 2. == 0.;
        let side = if even { -1. } else { 1. };
        let x = if in_station {
            if even { at.side * 2.16 } else { -at.side * 1.18 }
        } else {
            side * if is_tube(c, dist) || side <= 0. { 1.94 } else { gap_at(c, dist) + 1.93 }
        };
        // Upstairs in the ticket hall the same lamps hang from its ceiling.
        let hall = if in_station && view.flying() && (!airborne || room > 0.) { station_hall(c, at) } else { None };
        // A hall under the platforms takes the lamps only for somebody inside it.
        let height = match hall {
            Some(hall) if view.eye.position.y - pt.y > hall.y + 0.8 && !(hall.y < 0. && view.eye.position.y - pt.y > hall.y + 3.) => hall.y + 2.45,
            _ if in_station => 3.98,
            _ => 2.55,
        };
        let pos = c.place(dist, x * c.layout_sign(dist), height);
        let fixture = if c.tunnel(dist) {
            if !in_station && without_lamps(c, dist) { 0. } else { 1. }
        } else if roof > 0.2 {
            0.8 * roof
        } else if !seoul {
            0.42
        } else if in_station {
            mix(0.94, 0.21, sun * (1. - closed))
        } else {
            0.
        };
        Point {
            color: match (in_station, even) {
                (false, _) => palette.tube,
                (true, true) if korea => palette.daylight,
                (true, _) => palette.platform[!even as usize],
            },
            intensity: if in_station { 17.8 } else { 3.1 } * mix(fixture, 1., room) * (1. - smoothstep(9., 15., (dist - camd).abs())),
            position: v3(pos.x, pos.y, pos.z),
            distance: 12.,
            decay: 1.75,
        }
    });
    let mut centre = view.coaches[view.listener_car()].position;
    centre.y += floor + 1.82;
    let bounce = Point { color: palette.bounce, intensity: 0.92 + 0.84 * station, position: centre, distance: 9., decay: 1.96 };

    let air = if night {
        palette.night
    } else if dusk {
        palette.dusk
    } else {
        palette.sky_blue
    };
    let haze = match (seoul, night) {
        (true, true) => 0.00104,
        (true, false) => 0.00073,
        (false, true) => 0.0045,
        (false, false) => 0.00116,
    };
    let mut density = mix(TUNNEL_AIR[0] - TUNNEL_AIR[1] * station, haze, outside);
    if atrium != 0. {
        // Haze in the open strips would light up the depth of the tunnels.
        density = mix(density, mix(0.0034, 0.00008, open), atrium);
    }
    if let Some(hall) = hall.filter(|_| !airborne) {
        // From the tunnels the bright station is seen through clear air.
        let near = smoothstep(-160., -30., js::min(camd - hall.start, hall.end - camd));
        density = mix(density, js::min(density, 0.0034), near);
    }
    if seoul && outside != 0. && !night {
        backdrop_intensity *= 1.48;
    }
    Lighting {
        ambient,
        sun: direct,
        lamp,
        fill,
        dots,
        bounce,
        // Set by `oncoming` once the other trains have moved.
        beam: Spot::default(),
        fog: Fog { color: *palette.dark.clone().lerp(palette.inside, station * 0.65).lerp(air, outside), density },
        backdrop,
        backdrop_color: palette.dark,
        backdrop_intensity,
        backdrop_tint: rgb(1., 1., 1.),
        backdrop_fade: [0.; 2],
        second: None,
        reflection,
        reflection_intensity: 0.065 + 0.285 * interior + if surface { 0.27 } else { 0.36 } * exterior_light,
        open: (surface && night && !WEB_LOOK).then(|| city_night(outside)),
        reflection_yaw: if surface { 0. } else { pt.yaw + PI * 0.25 },
        probe_intensity: 0.,
        exposure: mix(mix(0.94 - 0.17 * station, pick(1.01, 0.81, 0.57), outside), 0.77, room),
        left,
        daylight: if seoul { outside } else { 0. },
        contrast: if seoul && !WEB_LOOK { pick(0., 0.5, 1.) * outside * (1. - room) } else { 0. },
        outside,
        station,
        glazing,
    }
}

impl Lighting {
    /// How bright the walls of a cab are, 0 to 1, whose own lamp is out: by the day,
    /// the lamps of a platform and the headlamps of a train that comes the other way.
    /// Drivers run with the lamp out at night and in tunnels, or they would not see
    /// the line for the reflections in the windscreen (the user, 2026-12-28). The
    /// panes to the saloon are covered or dark in every fleet and let nothing in.
    /// How much each adds is an estimate.
    pub fn cab(&self, day: LightMode, eye: Vector3) -> f64 {
        if WEB_LOOK {
            return 1.;
        }
        let sky = match day {
            LightMode::Day => 1.,
            LightMode::Dusk => 0.5,
            LightMode::Night => 0.,
        };
        let beam = if self.beam.intensity > 0. {
            let p = self.beam.position;
            let far = js::pow(js::pow(p.x - eye.x, 2.) + js::pow(p.y - eye.y, 2.) + js::pow(p.z - eye.z, 2.), 0.5);
            0.2 * (1. - smoothstep(15., 110., far))
        } else {
            0.
        };
        js::max(self.outside * sky, js::max(0.2 * self.station, beam))
    }
    /// `Traffic.beam` as of this frame.
    pub fn oncoming(&mut self, beam: Option<Beam>) {
        let at = |p: [f64; 3]| v3(p[0], p[1], p[2]);
        self.beam = Spot {
            color: PALETTE.beam,
            intensity: beam.map_or(0., |b| b.intensity),
            position: beam.map_or(Vector3::default(), |b| at(b.position)),
            target: beam.map_or(Vector3::default(), |b| at(b.target)),
            distance: if WEB_LOOK { 96. } else { 200. },
            angle: 0.42,
            penumbra: 0.8,
            decay: 1.42,
        };
    }
    /// Near an underground station, reflect its actual walls and lamps.
    /// The renderer keeps one probe, retaken when `index` changes.
    pub fn reflect_station(&mut self, c: &Course, view: &View) {
        self.probe_intensity = self.reflection_intensity;
        let airborne = view.flying() && view.flight.sky;
        let underground = if view.flying() { !airborne } else { c.tunnel(view.eye_distance) };
        let surface = c.line.code.starts_with('K') && !underground && indoors(c, view) < 0.5;
        // The probe stands on the platform and sees nothing of the ticket hall.
        if surface || self.station <= 0.02 || airborne {
            return;
        }
        let weight = smoothstep(0.02, 0.96, self.station);
        self.reflection =
            Reflection::Probe { index: c.nearest(view.eye_distance).index, weight, yaw: self.reflection_yaw };
        self.reflection_yaw = 0.;
        self.reflection_intensity = mix(self.reflection_intensity, 0.16 + 0.52 * self.station, weight);
    }
}
/// 높이 `h`도의 해가 지나는 공기의 두께. 머리 위가 1이다(Kasten과 Young, 1989).
fn air_mass(h: f64) -> f64 {
    1. / (js::sin(h * PI / 180.) + 0.50572 * js::pow(h + 6.07995, -1.6364))
}
/// 낮은 해의 빛 가운데 6도의 해에 견주어 남는 몫. 파랑이 먼저 준다. 두께 1마다 주는 비율은 공기의 산란과 옅은
/// 먼지로 어림했다. 해의 위쪽 끝까지 지평선 밑으로 내려가면 없다.
fn low_light(h: f64) -> [f64; 3] {
    if h <= -0.83 {
        return [0.; 3];
    }
    let more = air_mass(js::min(h, 6.)) - air_mass(6.);
    [0.17, 0.21, 0.30].map(|k| js::exp(-k * more))
}

impl Lighting {
    /// 낮에서 이어지는 저녁의 세기를 해가 진 하늘의 그림에 맞춘다. 하늘과 비치는 하늘은 낮과 같은 밝기로 두고, 그 그림이
    /// 낮의 것보다 땅에 덜 주는 빛은 하늘빛으로 돌려준다. 날씨까지 정한 뒤, `lower_sun` 앞에 부른다.
    pub fn keep_day(&mut self) {
        if self.left <= 0. || self.reflection != Reflection::Dusk {
            return;
        }
        let same = sky_level(Backdrop::Day) / sky_level(Backdrop::Dusk);
        let lost = PI * self.reflection_intensity * (glow_level(Reflection::Day) - same * glow_level(Reflection::Dusk));
        let sky = self.ambient.sky;
        self.ambient.intensity += self.left * lost / (0.2126 * sky.r + 0.7152 * sky.g + 0.0722 * sky.b);
        self.reflection_intensity *= mix(1., same, self.left);
        self.backdrop_intensity *= mix(1., same, self.left);
    }
    /// 저녁의 햇빛을 낮은 데서 오게 하고, 해의 높이 `height`(도)만큼 약하고 붉게 한다. 날씨까지 정한 뒤에 부른다.
    /// 굴속과 역 안의 등은 그대로 두고, 굴 어귀에서는 밖으로 나오며 서서히 바뀐다.
    pub fn lower_sun(&mut self, height: f64) {
        let share = smoothstep(0.55, 1., self.outside);
        if self.sun.extent < 30. || share <= 0. {
            return;
        }
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let Vector3 { x, y, z } = self.sun.target;
        let far = self.sun.position.distance_to(self.sun.target);
        let before = bright(self.sun.color) * (self.sun.position.y - y) / far;
        let (up, along) = js::sin_cos(mix(38., LOW_SUN, share) * PI / 180.);
        // 방위는 하늘 그림의 밝은 쪽 그대로다.
        let along = along / js::hypot(&[SUNWARD[0], SUNWARD[2]]);
        self.sun.position = v3(x + SUNWARD[0] * along * far, y + up * far, z + SUNWARD[2] * along * far);
        let [r, g, b] = low_light(height).map(|v| mix(1., v, share));
        self.sun.color.multiply(rgb(r, g, b));
        let lost = self.sun.intensity * (before - bright(self.sun.color) * up);
        self.ambient.intensity += SKY_SHARE * lost / bright(self.ambient.sky);
    }
}
/// 하늘 그림의 가운데 밝기. 높이 2도에서 60도까지를 파노라마에서 쟀고, 낮은 배경에서 누른 뒤의 값이다.
fn sky_level(sky: Backdrop) -> f64 {
    match sky {
        Backdrop::Day => 0.26,
        Backdrop::Dusk => 0.33,
        _ => 1.18,
    }
}
/// 반사의 파노라마가 위를 보는 면에 주는 빛. 역시 쟀다.
fn glow_level(from: Reflection) -> f64 {
    match from {
        Reflection::Day => 0.92,
        Reflection::Dusk => 0.29,
        _ => 3.42,
    }
}
impl Reflection {
    /// 비치는 그림에 든 하늘의 몫. 구름은 이만큼만 비친다. 역 안의 그림에는 하늘이 없다. 저녁 하늘에서 역 안으로 넘어가는
    /// 동안은 `split`이 나눈 몫을 되돌린다. 두 그림의 밝기가 달라 `weight`와는 다르다.
    pub fn sky(&self) -> f64 {
        match *self {
            Self::Day | Self::Dusk | Self::Turning { day: true, .. } => 1.,
            Self::Turning { day: false, weight } => {
                let (sky, hall) = ((1. - weight) * glow_level(Self::Dusk), weight * glow_level(Self::Hall));
                sky / (sky + hall)
            }
            Self::Hall | Self::Probe { .. } => 0.,
        }
    }
    /// 하늘의 그림이 위를 보는 면에 주는 빛. 역 안의 그림이면 그 전의 저녁 하늘로 친다.
    fn sky_glow(&self) -> f64 {
        let (day, dusk) = (glow_level(Self::Day), glow_level(Self::Dusk));
        match *self {
            Self::Day => day,
            Self::Turning { day: true, weight } => mix(dusk, day, weight),
            _ => dusk,
        }
    }
}
/// 구름이 위를 보는 면에 주는 빛을 지평선 쪽 구름의 밝기로 나눈 것. 추정이다.
const CLOUD_GLOW: f64 = 0.85;
/// 화질 낮음에서 배경의 그림이 바뀐 몫. 1도 동안의 `share` 가운데 0.09도에서만 바꾸므로 두 장을 그리는 것은 30~40초다.
/// 한순간에 바꾸면 지평선의 색이 튄다. 셈으로 6도에서 색차 14, -11.5도에서도 14다. 길이는 추정이다.
fn brief(share: f64) -> f64 {
    smoothstep(0.43, 0.57, share)
}
/// 낮과 저녁의 그림을 잠깐만 겹칠 때의 두 세기. 세기에 그림의 밝기를 곱한 값은 `share`만큼 고르게 옮기고 그림은
/// `swap`만큼 바꾼다. `from`과 `to`는 세기와 그림의 밝기다.
fn carry(from: [f64; 2], to: [f64; 2], share: f64, swap: f64) -> [f64; 2] {
    let (a, b) = (from[0] * from[1], to[0] * to[1]);
    let light = if a > 0. && b > 0. { a * js::pow(b / a, share) } else { mix(a, b, share) };
    [light * (1. - swap) / from[1], light * swap / to[1]]
}
/// 해가 진 뒤 그림을 바꾸는 몫. 밝기는 -12도까지 이어져 옮기고, 그림은 두 장을 겹치는 동안의 메모리와 셈이 늘지 않게
/// 1도 동안에만 바꾼다. 높이는 추정이다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkySwap {
    /// 저녁 하늘에서 밤하늘로. 밤의 하늘은 큐브가 네 배 크므로 저녁의 하늘을 어둡게 해 되도록 오래 쓴다.
    backdrop: f64,
    /// 지붕 밑이 비추는 것을 저녁 하늘에서 불 켜진 역으로. 가로등이 켜진 바로 뒤다.
    hall: f64,
}
impl SkySwap {
    /// 해의 높이(도)로만 정한다.
    pub fn at(height: f64) -> Self {
        Self { backdrop: 1. - smoothstep(-12., -11., height), hall: 1. - smoothstep(-2.5, -1.5, height) }
    }
}
/// `from`에서 `to`로 `share`만큼 옮긴 빛을, 그림이 `swap`만큼 바뀌었을 때의 두 세기로 나눈다. 값은 세기와 그림의 밝기다.
fn split(from: [f64; 2], to: [f64; 2], share: f64, swap: f64) -> [f64; 2] {
    let light = mix(from[0] * from[1], to[0] * to[1], share);
    [light * (1. - swap) / from[1], light * swap / to[1]]
}
/// 색과 세기의 곱이 고르게 바뀌도록 옮긴다.
fn shift(color: &mut Color, intensity: &mut f64, to: (Color, f64), share: f64) {
    let sum = mix(*intensity, to.1, share);
    if sum > 0. {
        color.lerp(to.0, to.1 * share / sum);
    }
    *intensity = sum;
}
impl Spot {
    fn turn_to(&mut self, to: &Self, share: f64) {
        shift(&mut self.color, &mut self.intensity, (to.color, to.intensity), share);
        self.position.lerp(to.position, share);
        self.target.lerp(to.target, share);
        self.distance = mix(self.distance, to.distance, share);
        self.angle = mix(self.angle, to.angle, share);
        self.penumbra = mix(self.penumbra, to.penumbra, share);
        self.decay = mix(self.decay, to.decay, share);
    }
}
impl Sun {
    fn turn_to(&mut self, to: &Self, share: f64) {
        if self.position != to.position {
            let dark = |s: &Self| s.intensity * (s.color.r + s.color.g + s.color.b) <= 0.;
            // 해가 진 저녁의 빛은 없으므로 그 방향도 뜻이 없다. 밤의 빛은 제 방향에서 서서히 켜진다.
            let share = if dark(self) {
                1.
            } else if dark(to) {
                0.
            } else {
                share
            };
            let (mut way, mut end) = (*self.position.clone().sub(self.target), *to.position.clone().sub(to.target));
            let far = mix(way.length(), end.length(), share);
            way.normalize().lerp(*end.normalize(), share).set_length(far);
            self.position = *way.add(self.target);
        }
        shift(&mut self.color, &mut self.intensity, (to.color, to.intensity), share);
    }
}
impl Lighting {
    /// 비치는 구름의 세기를 지붕 밑과 트인 곳에서. 맑은 하늘의 그림이 주던 빛을 하늘에 고르게 펴되, 눈에 보이는 구름보다
    /// 밝지 않다. 거친 면의 밝기는 전과 비슷하고, 저녁에는 보이는 구름을 따라 어두워진다.
    pub fn cloud_light(&self, horizon: Color) -> [f64; 2] {
        let seen = (0.2126 * horizon.r + 0.7152 * horizon.g + 0.0722 * horizon.b) * CLOUD_GLOW;
        let open = self.in_the_open();
        [(self.reflection_intensity, self.reflection), (open.intensity, open.reflection)].map(|(light, from)| if seen > 0. { js::min(1., light * from.sky_glow() / seen) } else { 0. })
    }
    /// 지붕 없는 곳의 것이 받는 빛.
    fn in_the_open(&self) -> Open {
        let same = Open { reflection: self.reflection, intensity: self.reflection_intensity, glow: rgb(0., 0., 0.), lit: rgb(0., 0., 0.) };
        self.open.unwrap_or(same)
    }
    /// 두 때의 사이로 옮긴다. `to`는 같은 곳의 뒤의 때이고, 둘 다 날씨와 낮은 해까지 정한 것이다. 같은 값은 그대로
    /// 남으므로 굴속은 바뀌지 않는다. `glazing`은 재질이라 부르는 쪽이 섞는다. `single`이면 배경의 하늘을
    /// 한 장만 쓰고, 바꾸는 30~40초에만 겹친다(`brief`). 반사는 섞어 둔 환경맵 하나를 읽으므로 그때에도 잇는다.
    /// `swap`은 저녁과 밤 사이에만 있고, 없으면 그림도 `share`만큼 바뀐다.
    pub fn turn_to(&mut self, to: &Self, share: f64, swap: Option<SkySwap>, single: bool) {
        let swap = swap.map(|s| if single { SkySwap { backdrop: brief(s.backdrop), ..s } } else { s });
        // 안개는 하늘을 따라 파래진다. 굴속에서는 고르게 섞기만 한다.
        let part = swap.map_or(0., |_| self.outside);
        if swap.is_some() {
            self.backdrop_tint = blue_hour(share);
            self.backdrop_fade = afterglow_lost(share);
        }
        // 저녁과 밤은 같은 하늘을 비추므로 세기만 옮긴다.
        self.open = (self.open.is_some() || to.open.is_some()).then(|| {
            let (mut now, end) = (self.in_the_open(), to.in_the_open());
            now.intensity = mix(now.intensity, end.intensity, share);
            now.glow.lerp(end.glow, share);
            now.lit.lerp(end.lit, share);
            now
        });
        self.ambient.sky.lerp(to.ambient.sky, share);
        self.ambient.ground.lerp(to.ambient.ground, share);
        self.ambient.intensity = mix(self.ambient.intensity, to.ambient.intensity, share);
        self.sun.turn_to(&to.sun, share);
        self.lamp.turn_to(&to.lamp, share);
        self.fill.turn_to(&to.fill, share);
        for (a, b) in self.dots.iter_mut().zip(&to.dots) {
            shift(&mut a.color, &mut a.intensity, (b.color, b.intensity), share);
        }
        self.fog.color = into_night(self.fog.color, to.fog.color, share, part);
        self.fog.density = mix(self.fog.density, to.fog.density, share);
        self.backdrop_color = into_night(self.backdrop_color, to.backdrop_color, share, part);
        self.exposure = mix(self.exposure, to.exposure, share);
        self.left = js::max(self.left, to.left);
        self.contrast = mix(self.contrast, to.contrast, share);

        let (a, b) = (self.backdrop_intensity, to.backdrop_intensity);
        if self.backdrop == to.backdrop {
            self.backdrop_intensity = mix(a, b, share);
        } else if let Some(s) = swap {
            let [first, second] = split([a, sky_level(self.backdrop)], [b, sky_level(to.backdrop)], share, s.backdrop);
            if s.backdrop >= 1. {
                (self.backdrop, self.backdrop_intensity) = (to.backdrop, second);
                (self.backdrop_tint, self.backdrop_fade) = (to.backdrop_tint, to.backdrop_fade);
            } else {
                self.backdrop_intensity = first;
                self.second = (s.backdrop > 0.).then_some((to.backdrop, second));
            }
        } else if single {
            let late = brief(share);
            let [first, second] = carry([a, sky_level(self.backdrop)], [b, sky_level(to.backdrop)], share, late);
            if late >= 1. {
                (self.backdrop, self.backdrop_intensity) = (to.backdrop, second);
            } else {
                self.backdrop_intensity = first;
                self.second = (late > 0.).then_some((to.backdrop, second));
            }
        } else {
            self.backdrop_intensity = a * (1. - share);
            self.second = Some((to.backdrop, b * share));
        }

        let (a, b) = (self.reflection_intensity, to.reflection_intensity);
        if self.reflection == to.reflection {
            self.reflection_intensity = mix(a, b, share);
        } else if let Some(s) = swap {
            let [first, second] = split([a, glow_level(self.reflection)], [b, glow_level(to.reflection)], share, s.hall);
            self.reflection_intensity = first + second;
            if s.hall >= 1. {
                self.reflection = to.reflection;
            } else if s.hall > 0. {
                self.reflection = Reflection::Turning { day: false, weight: second / self.reflection_intensity };
            }
        } else {
            let day = self.reflection == Reflection::Day;
            let rest = if day { a * (1. - share) } else { b * share };
            self.reflection_intensity = mix(a, b, share);
            self.reflection = Reflection::Turning { day, weight: rest / self.reflection_intensity };
        }
    }
}
/// Where the probe of a station is taken.
pub fn probe_position(c: &Course, index: usize) -> Vector3 {
    let at = c.frame(c.stations[index].d);
    v3(at.x, at.y + 2.22, at.z)
}

#[cfg(test)]
mod tests {
    use super::super::view::{Body, Mode};
    use super::*;
    use crate::geom::Quaternion;
    use crate::scene::derailment::Pose;
    use crate::scene::materials::{daylight_left, nightfall};
    use crate::scene::weather::{WeatherEffects, WeatherFrame};
    use crate::seoul::environment::Weather;
    use crate::seoul::network::{Database, departure};

    /// 트인 곳의 맑은 저녁. 세기와 색은 `lights`의 저녁과 같다.
    fn evening() -> Lighting {
        let palette = &*PALETTE;
        let target = v3(-3058.3, 41.8, 21495.7);
        let far = 75.;
        Lighting {
            ambient: Ambient { sky: palette.sky_light, ground: palette.ground_light, intensity: 0.574 },
            sun: Sun {
                color: palette.sunset,
                intensity: 0.877,
                position: v3(target.x + SUNWARD[0] * far, target.y + SUNWARD[1] * far, target.z + SUNWARD[2] * far),
                target,
                extent: 38.,
                far: 166.,
                ..Sun::default()
            },
            outside: 1.,
            ..Lighting::default()
        }
    }
    fn toward(l: &Lighting) -> [f64; 3] {
        let (p, t) = (l.sun.position, l.sun.target);
        let far = p.distance_to(t);
        [(p.x - t.x) / far, (p.y - t.y) / far, (p.z - t.z) / far]
    }
    fn lowered(height: f64) -> Lighting {
        let mut l = evening();
        l.lower_sun(height);
        l
    }

    /// 저녁의 빛은 낮은 데서 오고, 하늘의 밝은 쪽과 방위가 같다.
    #[test]
    fn the_evening_sun_is_low_and_keeps_its_bearing() {
        let l = lowered(3.);
        let [x, y, z] = toward(&l);
        assert!(js::abs(y - js::sin(LOW_SUN * PI / 180.)) < 1e-9, "{y}");
        assert!(js::abs(js::atan2(z, x) - js::atan2(SUNWARD[2], SUNWARD[0])) < 1e-9);
        // 그림자 지도의 깊이를 재는 거리는 그대로다.
        assert!(js::abs(l.sun.position.distance_to(l.sun.target) - 75.) < 0.01);
    }

    /// 해가 내려갈수록 빛이 약하고 붉어지며, 지고 나면 없다. 6도에서는 저녁의 세기 그대로다.
    #[test]
    fn the_evening_sun_fades_and_reddens() {
        let full = evening().sun.color;
        let start = lowered(6.).sun.color;
        assert!(js::abs(start.r - full.r) < 1e-9 && js::abs(start.b - full.b) < 1e-9);
        let mut last = start;
        for k in 1..=68 {
            let now = lowered(6. - 0.1 * f64::from(k)).sun.color;
            assert!(now.r < last.r && last.r - now.r < 0.04, "{k}: {} {}", last.r, now.r);
            assert!(now.b / now.r < last.b / last.r, "{k}");
            last = now;
        }
        assert!(last.r < 0.002, "{}", last.r);
        for height in [-0.83, -3., -5.] {
            let c = lowered(height).sun.color;
            assert_eq!([c.r, c.g, c.b], [0.; 3]);
        }
    }

    /// 트인 땅의 밝기는 저녁 내내 거의 같고, 전의 저녁보다 어두워지되 2할을 넘지 않는다.
    #[test]
    fn the_ground_keeps_its_light_through_the_evening() {
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let ground = |l: &Lighting| l.ambient.intensity * bright(l.ambient.sky) + l.sun.intensity * bright(l.sun.color) * toward(l)[1];
        let before = ground(&evening());
        let mut last = ground(&lowered(6.));
        for k in 0..=110 {
            let now = ground(&lowered(6. - 0.1 * f64::from(k)));
            assert!(now > 0.8 * before && now < before, "{k}: {now} {before}");
            assert!(js::abs(now - last) < 0.01 * before, "{k}: {last} {now}");
            last = now;
        }
    }

    /// 트인 곳의 맑은 낮, 저녁, 밤. 6월의 경계에서 `lights`와 날씨가 정하는 값이다.
    fn hours() -> [Lighting; 3] {
        let palette = &*PALETTE;
        let dusk = |height| Lighting {
            exposure: 0.81,
            backdrop: Backdrop::Dusk,
            backdrop_intensity: 1.0656,
            reflection: Reflection::Dusk,
            reflection_intensity: 0.178,
            fog: Fog { color: palette.dusk, density: 0.00073 },
            ..lowered(height)
        };
        let mut day = Lighting {
            exposure: 0.57,
            backdrop: Backdrop::Day,
            backdrop_intensity: 1.8,
            reflection: Reflection::Day,
            reflection_intensity: 0.405,
            fog: Fog { color: palette.sky_blue, density: 0.00104 },
            ..evening()
        };
        (day.ambient.intensity, day.sun.intensity, day.sun.color) = (1.967, 2.572, palette.sunlit);
        let mut night = Lighting {
            exposure: 1.01,
            backdrop: Backdrop::Dark,
            backdrop_intensity: 0.022,
            reflection: Reflection::Hall,
            reflection_intensity: 0.0726,
            open: Some(city_night(1.)),
            fog: Fog { color: palette.night, density: 0.00104 },
            ..evening()
        };
        (night.ambient.intensity, night.sun.intensity, night.sun.color) = (0.123, 0.105, palette.moonlit);
        [day, dusk(-5.), night]
    }

    /// 넘어가는 5분 동안 트인 땅의 밝기, 하늘과 반사의 세기가 1초에 2% 넘게 바뀌지 않고, 양 끝은 앞뒤의 때와 같다.
    #[test]
    fn the_light_turns_without_a_jump() {
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let sky = |l: &Lighting| {
            l.backdrop_intensity * sky_level(l.backdrop) + l.second.map_or(0., |(sky, light)| light * sky_level(sky))
        };
        let glow = |l: &Lighting| {
            l.reflection_intensity
                * match l.reflection {
                    Reflection::Turning { day, weight } => {
                        mix(glow_level(Reflection::Dusk), glow_level(if day { Reflection::Day } else { Reflection::Hall }), weight)
                    }
                    one => glow_level(one),
                }
        };
        let seen = |l: &Lighting| {
            let sun = l.sun.intensity * bright(l.sun.color) * toward(l)[1];
            let ground = l.ambient.intensity * bright(l.ambient.sky) + sun;
            let open = l.open.map_or(glow(l), |o| o.intensity * glow_level(o.reflection));
            let city = l.open.map_or(0., |o| bright(o.glow));
            [ground + PI * glow(l), sky(l), glow(l), ground + city + PI * open, open].map(|v| v * l.exposure)
        };
        let [day, _, night] = hours();
        for (from, to) in [(day, Lighting { sun: lowered(6.).sun, ambient: lowered(6.).ambient, ..hours()[1] }), (hours()[1], night)] {
            for single in [false, true] {
                let at = |share: f64| {
                    let mut l = from;
                    l.turn_to(&to, share, None, single);
                    l
                };
                for (end, whole) in [(at(0.), from), (at(1.), to)] {
                    for (a, b) in seen(&end).iter().zip(seen(&whole)) {
                        assert!(js::abs(a - b) < 1e-9, "{single}: {a} {b}");
                    }
                    assert!(js::abs(bright(end.fog.color) - bright(whole.fog.color)) < 1e-9);
                }
                let mut last = at(0.);
                for second in 1..=302 {
                    let share = smoothstep(0., 302., f64::from(second));
                    let now = at(share);
                    for (a, b) in seen(&now).iter().zip(seen(&last)) {
                        assert!(js::abs(a - b) < 0.02 * js::max(*a, b), "{single} {second}: {b} {a}");
                    }
                    assert!(now.sun.intensity * bright(now.sun.color) < 1e-3 || js::abs(toward(&now)[1] - toward(&last)[1]) < 0.005);
                    assert_eq!(now.second.is_some(), !single || share > 0.43 && share < 0.57);
                    last = now;
                }
            }
        }
    }

    /// 화질 낮음의 하늘은 1초에 20분의 1도 바뀌지 않고, 두 장을 겹치는 것은 40초를 넘지 않는다. 겹치는 하늘의 하나는
    /// 늘 저녁의 것이라 그리는 쪽이 큐브를 한 장만 든다.
    #[test]
    fn the_low_sky_crosses_briefly() {
        let [day, _, night] = hours();
        let dusk = |height: f64| Lighting { sun: lowered(height).sun, ambient: lowered(height).ambient, ..hours()[1] };
        for (edge, late) in [(6., false), (-11.5, true)] {
            // 해가 1도를 6분에 간다.
            let at = |second: i32| {
                let height = edge + 0.5 - f64::from(second) / 360.;
                let (mut l, to) = if late { (dusk(height), night) } else { (day, dusk(height)) };
                if late {
                    l.turn_to(&to, nightfall(height), Some(SkySwap::at(height)), true);
                } else {
                    l.turn_to(&to, 1. - smoothstep(edge - 0.5, edge + 0.5, height), None, true);
                }
                l
            };
            let (from, to) = (at(0).backdrop, at(360).backdrop);
            assert!(from != to && at(0).second.is_none() && at(360).second.is_none());
            // 화면의 빛 가운데 뒤의 하늘이 낸 몫.
            let part = |l: &Lighting| match l.second {
                Some((sky, light)) => {
                    assert!(l.backdrop == from && sky == to && (from == Backdrop::Dusk) != (to == Backdrop::Dusk));
                    let (a, b) = (l.backdrop_intensity * sky_level(from), light * sky_level(to));
                    b / (a + b)
                }
                None => f64::from(l.backdrop == to),
            };
            let (mut last, mut both) = (0., 0);
            for second in 0..=360 {
                let l = at(second);
                let now = part(&l);
                assert!(now >= last && now - last < 0.05, "{edge} {second}: {last} {now}");
                both += i32::from(l.second.is_some());
                last = now;
            }
            assert!(last >= 1. && both > 25 && both <= 40, "{edge}: {both}");
        }
    }

    /// 트인 땅은 해가 진 저녁보다 밤에 어둡되 알아볼 만큼은 밝고, 하늘도 저녁보다 덜 비친다.
    #[test]
    fn the_open_night_is_darker_than_the_evening() {
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let [_, dusk, night] = hours();
        let ground = |l: &Lighting| {
            let o = l.in_the_open();
            let sun = l.sun.intensity * bright(l.sun.color) * toward(l)[1];
            (l.ambient.intensity * bright(l.ambient.sky) + sun + bright(o.glow) + PI * o.intensity * glow_level(o.reflection)) * l.exposure
        };
        let share = ground(&night) / ground(&dusk);
        assert!(share > 0.45 && share < 0.65, "{share}");
        let sky = |l: &Lighting| l.in_the_open().intensity * l.exposure;
        assert!(night.in_the_open().reflection == Reflection::Dusk && sky(&night) < sky(&dusk));
        // 역과 차와 사람이 받는 빛은 전과 같다.
        assert!(night.reflection == Reflection::Hall && night.reflection_intensity == 0.0726);
        assert!(dusk.open.is_none());
    }

    /// 역에 다 들어온 차가 역 안의 빛으로 갈아탈 때 지붕의 밝기가 튀지 않는다.
    #[test]
    fn a_car_enters_the_lit_station_smoothly() {
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let [_, _, night] = hours();
        let open = night.in_the_open();
        let hall = PI * night.reflection_intensity * glow_level(night.reflection);
        let under = bright(open.lit) + PI * open.intensity * glow_level(open.reflection);
        assert!(js::abs(under - hall) < 0.03 * hall, "{hall} {under}");
    }

    /// 굴 어귀에서 밤의 빛으로 갈아탈 때 땅의 밝기가 튀지 않는다.
    #[test]
    fn the_night_opens_smoothly_at_a_mouth() {
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let light = |o: Open| bright(o.glow) + PI * o.intensity * glow_level(o.reflection);
        // `lights`가 어귀에서 `Hall`에 주는 세기.
        let before = PI * (0.065 + 0.27 * 0.028 * MOUTH) * glow_level(Reflection::Hall);
        let mut last = light(city_night(MOUTH));
        assert!(js::abs(last - before) < 0.03 * before, "{before} {last}");
        // 0.1 m씩.
        for k in 1..=170 {
            let now = light(city_night(smoothstep(-19., 17., 0.1 * f64::from(k))));
            assert!(now <= last + 1e-9 && last - now < 0.02 * before, "{k}: {last} {now}");
            last = now;
        }
        let glow = city_night(1.).glow;
        for (now, set) in [(glow.r, CITY_GLOW.r), (glow.g, CITY_GLOW.g), (glow.b, CITY_GLOW.b)] {
            assert!(js::abs(now - set) < 1e-12, "{now} {set}");
        }
    }

    /// 2호선의 `d`에서 `mode`로 본 맑은 때의 빛. 장면과 같은 차례로 정한다.
    fn seen_from(c: &Course, d: f64, mode: Mode, day: LightMode, height: f64, left: f64) -> Lighting {
        under(Weather::Clear, c, d, mode, day, height, left).0
    }
    /// `weather`일 때의 빛과 구름. 비와 눈의 알갱이는 뺀다.
    fn under(weather: Weather, c: &Course, d: f64, mode: Mode, day: LightMode, height: f64, left: f64) -> (Lighting, WeatherEffects) {
        let body = Body {
            cars: 10,
            length: 20.,
            width: 3.12,
            height: 3.8,
            floor: 1.1,
            cab: Vector3::default(),
            passenger: Vector3::default(),
            last_doors: [0.; 2],
            reach: [0.; 2],
        };
        let mut view = View::new(c, mode, 1.6);
        view.coaches = vec![Pose { position: Vector3::default(), rotation: Quaternion::default() }; 10];
        view.eye_distance = d;
        let motion = Motion { position: d - c.half_train, ..Motion::default() };
        let mut l = lights(c, &portals(c), &view, &motion, Lamps::default(), body.floor, day, left);
        let frame =
            WeatherFrame { course: c, view: &view, body: &body, speed: 0., doors: 0., weather, fall: 0., day };
        let mut effects = WeatherEffects::default();
        effects.update(&frame, &mut l);
        if day == LightMode::Dusk {
            l.keep_day();
            l.lower_sun(height);
        }
        (l, effects)
    }
    /// 밤의 트인 선로에서 전조등은 가까운 침목과 난간을 비추고 먼 전철주는 어둡게 둔다. 굴속, 낮, 안개등과
    /// 빛줄기를 그리는 위의 등은 그대로다.
    #[test]
    fn the_headlights_show_the_near_track() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K2", 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let all = portals(&c);
        // 굴 어귀와 역에서 멀고 앞이 곧은 곳.
        let place = |tunnel: bool| {
            let clear = |d: &f64| {
                let straight = [30_f64, 60., 90.].iter().all(|k| js::abs(c.frame(d + k).yaw - c.frame(*d).yaw) < 0.004);
                straight && c.tunnel(*d) == tunnel && all.iter().all(|p| js::abs(p.at - d) > 300.) && c.nearest(*d).away(*d) > 60.
            };
            (50..).map(|k| 10. * f64::from(k)).take_while(|d| *d < c.length - 500.).find(clear).unwrap()
        };
        let at = |head: f64, day: LightMode, foglight: bool| {
            let mut view = View::new(&c, Mode::Front, 1.6);
            view.coaches = vec![Pose { position: Vector3::default(), rotation: Quaternion::default() }; 10];
            view.eye_distance = head;
            let motion = Motion { position: c.shift(head, -c.half_train), ..Motion::default() };
            lights(&c, &all, &view, &motion, Lamps { headlight: true, foglight }, 1.1, day, 0.)
        };
        let (open, deep) = (place(false), place(true));
        let night = at(open, LightMode::Night, false);
        // 앞머리에서 `far` 앞, 옆으로 `side`, 레일에서 `up`인 면이 두 등에서 받는 빛. 면은 위나 열차를 본다.
        let falls = |far: f64, side: f64, up: f64, level: bool| -> f64 {
            let (p, way) = (c.place(open + far, side, up), c.frame(open + far));
            [&night.lamp, &night.fill]
                .into_iter()
                .map(|s| {
                    let (a, t) = (s.position, s.target);
                    let ray = [p.x - a.x, p.y - a.y, p.z - a.z];
                    let axis = [t.x - a.x, t.y - a.y, t.z - a.z];
                    let (r, long) = (js::hypot(&ray), js::hypot(&axis));
                    let along = (ray[0] * axis[0] + ray[1] * axis[1] + ray[2] * axis[2]) / (r * long);
                    let cone = smoothstep(js::cos(s.angle), js::cos(s.angle * (1. - s.penumbra)), along);
                    let end = js::max(0., 1. - js::pow(r / s.distance, 4.));
                    let facing = if level { -ray[1] / r } else { (ray[0] * way.dx + ray[2] * way.dz) / r };
                    let color = 0.2126 * s.color.r + 0.7152 * s.color.g + 0.0722 * s.color.b;
                    s.intensity * color * cone * js::pow(r, -s.decay) * end * end * js::max(0., facing)
                })
                .sum()
        };
        let sleeper = |far: f64| falls(far, 0., -0.16, true);
        let near = [10., 15., 20., 40., 80.].map(sleeper);
        // 전에는 10 m에서 0.39, 20 m에서 0.16이었다.
        assert!(near[0] > 1.1 && near[0] < 1.8 && near[1] > 0.55 && near[2] > 0.3, "{near:?}");
        assert!(near[3] < 0.1 && near[4] < 0.02, "{near:?}");
        for side in [-2.6, 2.6] {
            // 난간은 하얗게 타지 않고, 먼 난간과 전철주는 어둡다.
            for far in [7., 10., 12., 15., 20., 30.] {
                let rail = falls(far, side, 1., false);
                assert!(rail < 2.3, "{side} {far}: {rail}");
            }
            assert!(falls(15., side, 1., false) > 1.3);
            for far in [40., 60., 80.] {
                let (rail, mast) = (falls(far, side, 1., false), falls(far, 1.15 * side, 3., false));
                assert!(rail < 0.36 && mast < 0.2, "{side} {far}: {rail} {mast}");
            }
        }

        let set = |s: &Spot| [s.intensity, s.angle, s.penumbra, s.decay];
        let same = |s: &Spot, want: [f64; 4]| assert!(set(s).iter().zip(want).all(|(a, b)| js::abs(a - b) < 1e-9), "{s:?} {want:?}");
        same(&night.lamp, [40., 0.36, 0.85, 1.6]);
        same(&at(deep, LightMode::Night, false).fill, [63., 0.72, 0.86, 1.48]);
        same(&at(open, LightMode::Day, false).fill, [4., 0.72, 0.86, 1.48]);
        same(&at(open, LightMode::Night, true).fill, [114., 1.04, 0.86, 1.48]);
    }
    /// 전조등은 굽은 곳에서도 첫 차의 바로 앞에 있다. 안국을 300 m 지난 곳에서는 두 등이 5 m 넘게 차 안에 들어가,
    /// 실내등을 끈 운전실의 옆창 창틀에 흰 선이 떴다.
    #[test]
    fn the_headlights_stay_ahead_of_the_nose() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let (plan, tracks) = departure(&db, "K3", 0, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let all = portals(&c);
            let mut view = View::new(&c, Mode::Cab, 1.6);
            view.coaches = vec![Pose { position: Vector3::default(), rotation: Quaternion::default() }; 10];
            let mut slip = 0_f64;
            for k in 0..(c.length / 20.) as usize {
                let position = 20. * k as f64;
                let motion = Motion { position, ..Motion::default() };
                view.eye_distance = position + c.half_train;
                let l = lights(&c, &all, &view, &motion, Lamps { headlight: true, foglight: false }, 1.15, LightMode::Night, 0.);
                let car = c.coach(c.car(position, 0.));
                for at in [l.lamp.position, l.fill.position] {
                    let ahead = (at.x - car.x) * car.dx + (at.z - car.z) * car.dz - c.length_of_car / 2.;
                    assert!(ahead > 0.15 && ahead < 0.9, "{dir:+} {position}: {ahead:.2} m");
                }
                slip = slip.max((c.shift(position, c.half_train) - position - c.half_train).abs());
            }
            // 거리로 더했으면 어긋났을 만큼 굽은 곳을 지났다.
            assert!(slip > 1., "{dir:+}: {slip:.2} m");
        }
    }
    /// 땅과 하늘과 안개의 밝기에 노출을 곱한 값.
    fn shown(l: &Lighting) -> [f64; 3] {
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let sun = l.sun.intensity * bright(l.sun.color) * toward(l)[1];
        let ground = l.ambient.intensity * bright(l.ambient.sky) + sun + PI * l.reflection_intensity * glow_level(l.reflection);
        [ground, l.backdrop_intensity * sky_level(l.backdrop), bright(l.fog.color)].map(|v| v * l.exposure)
    }

    /// 해가 6.5도에서 -4.5도로 내려가는 동안 땅이 낮에서 전의 저녁까지 끊기지 않고 어두워진다. 낮과 밤, 굴속은
    /// 낮의 몫이 있어도 그대로다.
    #[test]
    fn the_evening_darkens_with_the_sun() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K2", 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let all = portals(&c);
        // 굴 어귀와 역에서 먼 곳.
        let place = |tunnel: bool| {
            let clear = |d: &f64| {
                c.tunnel(*d) == tunnel && all.iter().all(|p| js::abs(p.at - d) > 300.) && c.nearest(*d).away(*d) > 60.
            };
            (50..).map(|k| 10. * f64::from(k)).take_while(|d| *d < c.length - 500.).find(clear).unwrap()
        };
        let (open, deep) = (place(false), place(true));
        let evening = |height: f64| shown(&seen_from(&c, open, Mode::Cab, LightMode::Dusk, height, daylight_left(height)));

        let day = shown(&seen_from(&c, open, Mode::Cab, LightMode::Day, 7., 0.));
        let start = evening(6.5);
        assert!(start[0] > 0.8 * day[0] && start[0] < 1.05 * day[0], "{day:?} {start:?}");
        assert!((1..3).all(|i| js::abs(start[i] - day[i]) < 0.05 * day[i]), "{day:?} {start:?}");
        let mut last = start;
        for k in 1..=110 {
            let now = evening(6.5 - 0.1 * f64::from(k));
            assert!(now[0] < last[0] + 1e-9 && last[0] - now[0] < 0.03 * last[0], "{k}: {last:?} {now:?}");
            assert!((1..3).all(|i| js::abs(now[i] - last[i]) < 0.02 * last[i]), "{k}: {last:?} {now:?}");
            last = now;
        }
        let old = shown(&seen_from(&c, open, Mode::Cab, LightMode::Dusk, -4.5, 0.));
        assert!(old.iter().zip(last).all(|(a, b)| js::abs(a - b) < 1e-9), "{old:?} {last:?}");
        assert!(evening(5.)[0] > 2. * old[0]);

        for (d, mode, day) in [
            (open, Mode::Cab, LightMode::Day),
            (open, Mode::Cab, LightMode::Night),
            (deep, Mode::Cab, LightMode::Dusk),
            (deep, Mode::Passenger, LightMode::Dusk),
        ] {
            let [a, b] = [0., 0.8].map(|left| seen_from(&c, d, mode, day, 5., left));
            let list = |l: &Lighting| {
                let [ground, sky, fog] = shown(l);
                [ground, sky, fog, l.exposure, l.contrast, l.sun.intensity, l.ambient.intensity, l.reflection_intensity, l.dots[1].intensity]
            };
            assert!(list(&a).iter().zip(list(&b)).all(|(a, b)| js::abs(a - b) < 1e-12) && b.left <= 0., "{mode:?} {day:?}");
        }
    }

    /// 해가 0도에서 -12도로 내려가는 동안 하늘, 트인 땅, 안개는 어두워지기만 하고 튀지 않는다. 지붕 밑도 갑자기 바뀌지
    /// 않는다. 두 끝은 저녁과 밤 그대로이고, 그림이 겹치는 것은 1도씩, 화질 낮음의 배경은 0.1도 안쪽뿐이다.
    #[test]
    fn the_twilight_fades_with_the_sun() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K2", 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let all = portals(&c);
        let clear = |d: &f64| !c.tunnel(*d) && all.iter().all(|p| js::abs(p.at - d) > 300.) && c.nearest(*d).away(*d) > 60.;
        let open = (50..).map(|k| 10. * f64::from(k)).take_while(|d| *d < c.length - 500.).find(clear).unwrap();
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        // 트인 땅, 하늘, 안개, 지붕 밑. 파란 색은 하늘의 밝기를 바꾸지 않는다고 본다.
        let seen = |l: &Lighting| {
            let ground = l.ambient.intensity * bright(l.ambient.sky) + l.sun.intensity * bright(l.sun.color) * toward(l)[1];
            let o = l.in_the_open();
            let hall = match l.reflection {
                Reflection::Turning { weight, .. } => mix(glow_level(Reflection::Dusk), glow_level(Reflection::Hall), weight),
                one => glow_level(one),
            };
            let sky = l.backdrop_intensity * sky_level(l.backdrop) + l.second.map_or(0., |(sky, light)| light * sky_level(sky));
            let street = ground + bright(o.glow) + PI * o.intensity * glow_level(o.reflection);
            [street, sky, bright(l.fog.color), ground + PI * l.reflection_intensity * hall].map(|v| v * l.exposure)
        };
        let of = |day, height| seen_from(&c, open, Mode::Cab, day, height, daylight_left(height));
        let at = |height: f64, single: bool| {
            let mut l = of(LightMode::Dusk, height);
            l.turn_to(&of(LightMode::Night, height), nightfall(height), Some(SkySwap::at(height)), single);
            l
        };
        for single in [false, true] {
            for (end, whole) in [(at(0., single), of(LightMode::Dusk, 0.)), (at(-12., single), of(LightMode::Night, -12.))] {
                assert!(seen(&end).iter().zip(seen(&whole)).all(|(a, b)| js::abs(a - b) < 1e-9), "{single}");
                assert!(end.backdrop == whole.backdrop && end.second.is_none() && end.reflection == whole.reflection);
                assert!(end.backdrop_fade == [0.; 2] && end.backdrop_tint.r >= 1.);
            }
            let mut last = seen(&at(0., single));
            for k in 1..=600 {
                let height = -0.02 * f64::from(k);
                let l = at(height, single);
                let now = seen(&l);
                for (i, (a, b)) in now.iter().zip(last).enumerate() {
                    assert!(js::abs(a - b) < 0.02 * b && (i == 3 || *a < b * 1.0005), "{single} {height} {i}: {b} {a}");
                }
                let blend = matches!(l.reflection, Reflection::Turning { .. });
                let reach = if single { 0.047 } else { 0.499 };
                assert_eq!(l.second.is_some(), js::abs(height + 11.5) < reach, "{single} {height}");
                assert!(!blend || height < -1.499 && height > -2.501, "{height}");
                last = now;
            }
        }
        // 시민박명이 끝날 때에도 하늘은 밤보다 훨씬 밝다.
        let sky = |height| seen(&at(height, false))[1];
        assert!(sky(-6.) > 3. * sky(-12.) && sky(-6.) < 0.4 * sky(0.));
    }

    /// 해가 6도에서 -12도로 내려가는 동안 비치는 구름의 몫과 비치는 빛이 튀지 않는다. 지붕 밑의 그림이 역 안으로 다 바뀔
    /// 때까지는 구름이 맑은 하늘을 가린다. 맑은 날에는 구름이 없다.
    #[test]
    fn the_reflected_clouds_darken_without_a_jump() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K2", 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let all = portals(&c);
        let clear = |d: &f64| !c.tunnel(*d) && all.iter().all(|p| js::abs(p.at - d) > 300.) && c.nearest(*d).away(*d) > 60.;
        let open = (50..).map(|k| 10. * f64::from(k)).take_while(|d| *d < c.length - 500.).find(clear).unwrap();
        let bright = |c: Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
        let of = |weather, day, height| under(weather, &c, open, Mode::Cab, day, height, daylight_left(height));
        let at = |weather, height: f64, single: bool| {
            let (mut l, mut w) = of(weather, LightMode::Dusk, height);
            if height < 0. {
                let (to, later) = of(weather, LightMode::Night, height);
                w.turn_to(&later, nightfall(height), l.outside);
                l.turn_to(&to, nightfall(height), Some(SkySwap::at(height)), single);
            }
            (l, w)
        };
        for single in [false, true] {
            assert!((0..=36).all(|k| at(Weather::Clear, 6. - 0.5 * f64::from(k), single).1.clouds.is_none()));
            for weather in [Weather::Cloudy, Weather::Rain, Weather::Snow, Weather::Fog] {
                // 지붕 밑에 비치는 하늘의 몫과 빛, 구름의 밝기.
                let seen = |height: f64| {
                    let (l, w) = at(weather, height, single);
                    let clouds = w.clouds.unwrap();
                    let hall = match l.reflection {
                        Reflection::Turning { weight, .. } => mix(glow_level(Reflection::Dusk), glow_level(Reflection::Hall), weight),
                        one => glow_level(one),
                    };
                    let (sky, grey) = (l.reflection.sky(), bright(clouds.horizon));
                    let lit = l.cloud_light(clouds.horizon);
                    assert!(lit.iter().all(|v| *v > 0. && *v <= 1.), "{weather:?} {height}: {lit:?}");
                    [sky, mix(l.reflection_intensity * hall, grey * lit[0], sky * clouds.cover), grey]
                };
                let mut last = seen(6.);
                assert_eq!(last[0], 1.);
                for k in 1..=900 {
                    let height = 6. - 0.02 * f64::from(k);
                    let now = seen(height);
                    assert!(now[0] <= last[0] + 1e-9 && last[0] - now[0] < 0.04, "{weather:?} {height}: {last:?} {now:?}");
                    assert!(js::abs(now[1] - last[1]) < 0.04 * js::max(now[1], last[1]), "{single} {weather:?} {height}: {last:?} {now:?}");
                    assert!(now[2] <= last[2] + 1e-9, "{weather:?} {height}: {last:?} {now:?}");
                    assert!(if height > -1.499 { now[0] == 1. } else { height > -2.501 || now[0] == 0. }, "{height}: {now:?}");
                    last = now;
                }
            }
        }
    }

    /// 굴속에서는 때가 달라도 값이 같고, 넘어가는 동안에도 한 치도 바뀌지 않는다.
    #[test]
    fn the_turn_leaves_the_tunnels_alone() {
        let mut tunnel = evening();
        (tunnel.outside, tunnel.sun.extent, tunnel.exposure, tunnel.lamp.intensity) = (0., 16., 0.94, 132.);
        for share in [0.01, 0.37, 0.5, 0.99] {
            for swap in [None, Some(SkySwap::at(-1.)), Some(SkySwap::at(-7.))] {
                let mut l = tunnel;
                l.turn_to(&tunnel, share, swap, false);
                // 굴속에서는 하늘이 보이지 않아 그 색은 쓰이지 않는다.
                (l.backdrop_tint, l.backdrop_fade) = (tunnel.backdrop_tint, tunnel.backdrop_fade);
                assert_eq!(format!("{l:?}"), format!("{tunnel:?}"), "{share}");
            }
        }
    }

    /// 굴속의 등은 그대로이고, 굴 어귀에서 빛의 방향과 세기가 튀지 않는다.
    #[test]
    fn the_evening_sun_leaves_the_tunnels_alone() {
        let same = |a: &Lighting, b: &Lighting| {
            a.sun.position == b.sun.position && a.sun.color == b.sun.color && a.ambient.intensity == b.ambient.intensity
        };
        for (extent, outside) in [(16., 0.), (16., 1.), (38., 0.), (38., 0.54)] {
            let mut l = evening();
            (l.sun.extent, l.outside) = (extent, outside);
            let before = l;
            l.lower_sun(-2.);
            assert!(same(&l, &before), "{extent} {outside}");
        }
        let at = |outside: f64| {
            let mut l = evening();
            l.outside = outside;
            l.lower_sun(-2.);
            [toward(&l)[1], l.sun.color.r, l.ambient.intensity]
        };
        let mut last = at(0.55);
        for k in 1..=45 {
            let now = at(0.55 + 0.01 * f64::from(k));
            assert!(now.iter().zip(last).all(|(a, b)| js::abs(a - b) < 0.05), "{k}: {last:?} {now:?}");
            last = now;
        }
    }
}
