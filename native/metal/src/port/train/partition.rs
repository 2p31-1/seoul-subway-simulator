//! The wall between the cab and the saloon, and the open front of the
//! driverless trains, which have no such wall. New in the app; the web drew one
//! wall with three wide windows for every fleet.
//!
//! Positions are metres from the centre of the wall and from the floor, seen
//! from the saloon looking forward (+x is right). They are read off photographs
//! by proportion, not off drawings:
//! Line 9 https://2427junction.com/61a-6965kr.jpg and 61a-6966kr.jpg,
//! Gyeonggang Line 61a-1gg13.jpg, AREX 61a-52012.jpg,
//! driverless fronts 61a-7d123.jpg, 61a-40206.jpg, 61a-8ui13.jpg, 61a-8gp20.jpg, 61a-8i116.jpg.
use crate::js;
use crate::train::airport_interior::GANGWAY;
use crate::train::crew_window::korean_eye;
use crate::train::dx_front::{HEADER, dx_cover, dx_front};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::gtx_interior::gtx_end_led;
use crate::train::light_fronts::{LAMPS, has_front, light_cover, light_front};
use crate::train::light_rail_interior::front_seats;
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::shell::CarSpace;
use crate::train::util::rgb;

const WALL: f64 = rgb(0xe4e4df);
const BACK: f64 = rgb(0xc9c8bf);
const STEEL: f64 = rgb(0xb9bec0);
const SEAM: f64 = rgb(0x8f9494);
const RED: f64 = rgb(0xbd2028);
/// Farther than the side of any car.
const FAR: f64 = 9.;
/// The end walls of GTX-A.
const PALE_BLUE: f64 = rgb(0x96b0c1);

/// Trains without a driver. The passengers look out of the front.
/// The three in `automated::open_end` have their own front as well.
pub fn driverless(code: &str) -> bool {
    matches!(code, "Kb" | "Kg" | "Kl" | "Km" | "Kp") || super::automated::open_end(code)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pane {
    /// A pale blind is always drawn.
    Blind,
    /// A black curtain is always drawn.
    Dark,
    /// Something brown stands right behind it.
    Brown,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leaf {
    Painted,
    Steel,
    /// Steel rolled with small flowers, with slots at the foot.
    Rolled,
}
/// Centre and size.
type Field = [f64; 4];
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    /// Centre of the door when it is on the right. It is mirrored for the
    /// fleets whose driver sits on the right.
    pub door: f64,
    pub width: f64,
    pub window: [f64; 3],
    pub pane: Pane,
    pub leaf: Leaf,
    pub paint: f64,
    pub vents: &'static [Field],
    pub hatches: &'static [Field],
    pub frames: &'static [Field],
    /// Sheets of steel over the wall: from, to, foot and top.
    pub plates: &'static [Field],
    /// A cabinet which stands on the floor and carries the hatches and the
    /// extinguisher, by its centre, width and height.
    pub cabinet: Option<[f64; 3]>,
    /// A grab rail across the wall, by its ends and height.
    pub rail: Option<[f64; 3]>,
    /// Recess of the extinguisher, if it is on this wall, and the intercom, by centre.
    pub extinguisher: Option<[f64; 2]>,
    pub call: [f64; 2],
    /// The white box of the intercom, where it stands apart from its red sign.
    pub intercom: Option<[f64; 2]>,
    /// The sign of the car that takes bicycles, by its centre.
    pub bicycle: Option<[f64; 2]>,
}
/// Seen on 9003, mirrored here so that its door is on the right. The photograph
/// is older than 2018, when Line 9 got blinds like those of the other
/// operators (Namuwiki, Seoul Subway Line 9); until then the track could be seen.
const NINE: Wall = Wall {
    door: 1.06, width: 0.58, window: [1.42, 0.37, 0.71], pane: Pane::Blind, leaf: Leaf::Rolled, paint: WALL,
    vents: &[[1.06, 0.18, 0.4, 0.16]],
    hatches: &[[0.14, 0.67, 1.03, 1.2], [-0.87, 1.51, 0.65, 1.05]],
    frames: &[],
    plates: &[], cabinet: None,
    rail: None, extinguisher: Some([-0.67, 0.41]), call: [0.5, 1.5], intercom: None, bicycle: None,
};
/// Seen on a new train of Line 2 in July 2023, the kind that runs the Sinjeong
/// branch here (2045 and 2545). Its door stood open, so its window is an
/// estimate, and so are the parts above the waist. The older 2017 takes it by
/// estimate.
/// https://mediahub.seoul.go.kr/uploads/mediahub/2023/07/JGRQSvQGPsTQZtcwvsmiXyLaYKyzGqUa.png
const SEOUL: Wall = Wall {
    door: 1.02, width: 0.6, window: [1.43, 0.32, 0.7], pane: Pane::Blind, leaf: Leaf::Steel, paint: WALL,
    vents: &[],
    hatches: &[[-0.04, 0.45, 0.6, 0.62]],
    frames: &[],
    plates: &[], cabinet: None,
    rail: Some([-0.6, 0.26, 1.1]), extinguisher: Some([0.47, 0.47]), call: [0.47, 1.5], intercom: None, bicycle: None,
};
/// Seen on 371006 (61a-1gg13.jpg).
const KORAIL: Wall = Wall {
    door: 0.98, width: 0.56, window: [1.43, 0.32, 0.68], pane: Pane::Blind, leaf: Leaf::Rolled, paint: WALL,
    vents: &[],
    hatches: &[[-0.91, 0.7, 0.6, 1.14], [0.15, 1.21, 0.97, 0.7], [-0.05, 0.46, 0.58, 0.64]],
    frames: &[[-0.93, 1.82, 0.53, 0.37], [0.14, 1.82, 0.53, 0.37]],
    plates: &[], cabinet: None,
    rail: None, extinguisher: Some([0.45, 0.48]), call: [-0.49, 1.19], intercom: None, bicycle: None,
};
/// The four groups of slots at the foot of the crew door on car 1.
/// Proportions from 371006, a first-batch 3710xx cab car like 371012.
/// https://2427junction.com/61a-1gg13.jpg
const GYEONGGANG: Wall = Wall {
    vents: &[
        [0.8, 0.18, 0.094, 0.17], [0.92, 0.18, 0.094, 0.17],
        [1.04, 0.18, 0.094, 0.17], [1.16, 0.18, 0.094, 0.17],
    ],
    ..KORAIL
};
/// Seen on 351955, which is of the same design as 312014. The later sets of the
/// 312000 series, 312025 among them, come from another builder.
const MODERN: Wall = Wall {
    door: 0.98, width: 0.56, window: [1.44, 0.35, 0.69], pane: Pane::Blind, leaf: Leaf::Steel, paint: rgb(0x777a7f),
    vents: &[],
    hatches: &[[0.15, 1.43, 0.95, 1.17], [-0.04, 0.45, 0.55, 0.6]],
    frames: &[[-0.8, 1.64, 0.4, 0.4]],
    plates: &[], cabinet: None,
    rail: Some([-1.07, -0.6, 1.05]), extinguisher: Some([0.455, 0.42]), call: [-0.47, 0.99], intercom: None, bicycle: None,
};
/// Seen on the first batch of the 2000 series. The extinguisher and the sign are
/// by the door on 1102 and 1105 of the express.
const AIRPORT: Wall = Wall {
    door: 0.9, width: 0.56, window: [1.44, 0.29, 0.68], pane: Pane::Dark, leaf: Leaf::Painted, paint: WALL,
    vents: &[[-0.4, 2.06, 0.65, 0.09], [-0.4, 0.05, 0.62, 0.07]],
    hatches: &[[-0.82, 1.56, 0.39, 0.75], [-0.18, 1.56, 0.85, 0.75], [-0.82, 0.6, 0.39, 1.], [-0.18, 0.6, 0.85, 1.]],
    frames: &[],
    plates: &[], cabinet: None,
    rail: None, extinguisher: Some([0.42, 0.42]), call: [0.42, 1.5], intercom: None, bicycle: None,
};
/// Seen on the mock-up of the 150 km/h trains, of which 223 is one, in May 2023.
/// Its door stood open, so the height of the window is an estimate.
/// https://cdn.redaily.co.kr/news/photo/202305/5872_9228_1130.png
const NEW_AIRPORT: Wall = Wall {
    door: 0.96, width: 0.55, window: [1.42, 0.22, 0.66], pane: Pane::Dark, leaf: Leaf::Painted, paint: WALL,
    vents: &[],
    hatches: &[[-0.68, 1.59, 0.82, 0.68], [0., 1.59, 0.52, 0.68], [-0.8, 0.57, 0.68, 1.08], [-0.1, 0.57, 0.69, 1.08]],
    frames: &[],
    plates: &[], cabinet: None,
    rail: Some([-1.14, 0.25, 1.18]), extinguisher: Some([0.46, 0.42]), call: [0.42, 1.37], intercom: None, bicycle: None,
};
/// GTX-A. The doorway, just off the centre, and its blue frame are seen through
/// the windscreen of A001, and the blue wall with the display, the red sign and
/// the white box at the other end of that car (press day, 6 November 2023). Its
/// extinguishers are in the pillars of the doors. The leaf was open, so its
/// colour and window are an estimate, and the place of the sign is taken from
/// the other end.
/// https://img1.newsis.com/2023/11/06/NISI20231106_0020118425_web.jpg
/// https://img1.newsis.com/2023/11/06/NISI20231106_0020118427_web.jpg
const GTX: Wall = Wall {
    door: 0.42, width: 0.68, window: [1.42, 0.3, 0.68], pane: Pane::Dark, leaf: Leaf::Painted, paint: PALE_BLUE,
    vents: &[],
    hatches: &[],
    frames: &[],
    plates: &[], cabinet: None,
    rail: None, extinguisher: None, call: [1.02, 1.5], intercom: Some([1.02, 1.15]), bicycle: None,
};
/// Seen on set 736 of line 7, mirrored here like NINE. People hide the lower
/// half of its door, so the height of the window is an estimate.
/// https://transphoto.org/photo/1871209/
const SEVEN: Wall = Wall {
    door: 1.01, width: 0.62, window: [1.42, 0.31, 0.7], pane: Pane::Brown, leaf: Leaf::Steel, paint: WALL,
    vents: &[],
    hatches: &[[0.08, 0.46, 0.76, 0.49]],
    frames: &[[-0.42, 1.46, 0.23, 0.33]],
    plates: &[], cabinet: None,
    rail: None, extinguisher: Some([-0.81, 0.47]), call: [0.48, 1.3], intercom: Some([0.48, 1.72]), bicycle: Some([-0.02, 1.05]),
};
/// Seen on 8017 in August 2024. That of line 7 without the sign for bicycles.
/// https://blog.naver.com/qkrtmdwns0x/223549758890
const EIGHT: Wall = Wall {
    door: 1.1, width: 0.58, window: [1.4, 0.3, 0.62],
    hatches: &[[0.23, 0.48, 0.75, 0.49]], frames: &[[-0.23, 1.4, 0.22, 0.31]],
    extinguisher: Some([-0.66, 0.42]), call: [0.63, 1.27], intercom: Some([0.67, 1.7]), bicycle: None,
    ..SEVEN
};
/// Seen on 6017 in April 2025. https://blog.naver.com/sedongjae33/223847091571
const SIX: Wall = Wall {
    door: 1.12, width: 0.55, window: [1.42, 0.3, 0.66], pane: Pane::Dark, leaf: Leaf::Rolled,
    hatches: &[[0.23, 1.78, 0.96, 0.66]], frames: &[[-0.5, 1.52, 0.24, 0.31]],
    extinguisher: Some([-0.72, 0.42]), call: [0.72, 1.3], intercom: None, bicycle: None,
    ..SEVEN
};
/// Seen on 1017 in May 2022, with a cabinet in the middle. How far that stands
/// out is an estimate. The wall is 2.58 m wide here, narrower than the others,
/// and all is measured across that. https://blog.naver.com/koun15055/222732593351
const INCHEON: Wall = Wall {
    door: 0.96, width: 0.54, window: [1.39, 0.29, 0.72], pane: Pane::Dark, leaf: Leaf::Rolled, paint: rgb(0xcfd5d8),
    hatches: &[[-0.262, 1.54, 0.835, 0.57], [0.018, 1.01, 0.34, 0.46], [-0.444, 1.01, 0.49, 0.46], [-0.444, 0.42, 0.49, 0.65]],
    plates: &[[-FAR, 0.67, 0., 1.38]], cabinet: Some([-0.253, 0.906, 1.85]),
    rail: None, extinguisher: Some([0.018, 0.42]), call: [0.51, 1.54],
    ..SEOUL
};
/// Seen on 4059, of the same batch as 4058, in May 2025.
/// https://blog.naver.com/sedongjae33/223443525769
const FOUR: Wall = Wall {
    leaf: Leaf::Rolled, paint: rgb(0xdcd7cb), vents: &[[1.02, 0.185, 0.35, 0.17]],
    hatches: &[[-0.02, 0.45, 0.64, 0.62]], plates: &[[-FAR, 0.33, 0., 0.8]], rail: Some([-1.3, 0.38, 0.85]),
    extinguisher: Some([0.5, 0.42]), call: [-0.5, 1.42], intercom: Some([-0.5, 1.11]),
    ..SEOUL
};
/// Seen on 311047 in June 2024. There is a round fan over the door.
/// https://blog.naver.com/qkrtmdwns0x/223497686464
const SECOND: Wall = Wall {
    door: 1.03, width: 0.54, window: [1.43, 0.31, 0.66], vents: &[[1.09, 2.1, 0.27, 0.24]],
    hatches: &[[-0.01, 0.43, 0.62, 0.5]], frames: &[[-0.98, 1.85, 0.56, 0.4], [0.06, 1.85, 0.57, 0.4]],
    extinguisher: Some([0.48, 0.42]), call: [-0.52, 1.3],
    ..KORAIL
};
/// Seen on 321017 in June 2025. The fan over the door is on 321909.
/// https://blog.naver.com/sedongjae33/223887070555
const JUNGANG: Wall = Wall {
    vents: &[[1.09, 2.1, 0.27, 0.24], [1.03, 0.185, 0.35, 0.17]],
    frames: &[[-1.05, 1.57, 0.57, 0.41], [-0.01, 1.57, 0.57, 0.41]], call: [-0.5, 1.2], intercom: Some([-0.5, 1.48]),
    ..SECOND
};
/// Seen on 361004 in August 2024 and on 361001.
/// https://blog.naver.com/qkrtmdwns0x/222904235459
const GYEONGCHUN: Wall = Wall {
    window: [1.42, 0.36, 0.66], vents: &[[1.03, 0.185, 0.35, 0.17]], hatches: &[[-0.03, 0.45, 0.58, 0.6]],
    plates: &[[-FAR, -0.36, 0., 0.33]],
    extinguisher: Some([0.46, 0.42]), call: [-0.48, 1.2], intercom: Some([-0.48, 1.48]),
    ..JUNGANG
};
/// Seen on 391016 and 391911, of the same batch as 391017. The frames hang a
/// little lower here, clear of the number. https://blog.naver.com/qkrtmdwns0x/223309715545
const SEOHAE: Wall = Wall {
    window: [1.45, 0.28, 0.66], vents: &[[0.98, 0.185, 0.35, 0.17]],
    hatches: &[[0.2, 1.26, 0.95, 0.84], [0., 0.45, 0.6, 0.66]],
    frames: &[[-0.89, 1.9, 0.55, 0.38], [0.19, 1.9, 0.53, 0.38]],
    extinguisher: Some([0.5, 0.42]), call: [-0.45, 1.43], intercom: Some([-0.45, 1.12]),
    ..KORAIL
};
/// Seen on 312025 in May 2025, whose ceiling is higher than here, so the frames
/// are lower and flatter. https://blog.naver.com/sedongjae33/223855127515
const WOOJIN: Wall = Wall {
    window: [1.41, 0.36, 0.65], vents: &[[0.98, 0.185, 0.35, 0.17]],
    hatches: &[[0.15, 1.29, 1., 0.9], [-0.06, 0.46, 0.58, 0.63]],
    plates: &[[-FAR, -0.43, 0., 1.17], [-0.33, 0.63, 0.86, 1.17], [-0.33, 0.21, 0.17, 0.75]],
    frames: &[[-0.94, 1.925, 0.57, 0.33], [0.2, 1.925, 0.57, 0.33]],
    rail: Some([-1.29, -0.68, 1.02]), extinguisher: Some([0.45, 0.42]), call: [-0.54, 1.3], intercom: Some([-0.54, 1.0]),
    ..KORAIL
};

/// None on the driverless trains. The walls of 2058, 3016, 5101, 5111, 2823 and
/// 351017 have not been seen, and take that of the next relation.
pub fn wall(f: &TrainSpec) -> Option<Wall> {
    if driverless(&f.code) {
        return None;
    }
    Some(match &*f.code {
        "K4" => FOUR,
        "K6" => SIX,
        "K7" => SEVEN,
        "K8" => EIGHT,
        "Ka" => INCHEON,
        "Kc" => JUNGANG,
        "Kf" => GYEONGCHUN,
        "Ki" => SEOHAE,
        "K1" if f.number == "311047" => SECOND,
        "K1" if f.number == "312025" => WOOJIN,
        "K1" if f.number == "312014" => MODERN,
        "Kh" => GYEONGGANG,
        "K1" | "Kd" => KORAIL,
        "Ke" => NEW_AIRPORT,
        "KeX" => AIRPORT,
        "Ko" => GTX,
        "K9" => NINE,
        // Dark behind the pane in 3041, 5124 and set 259. The rest was not seen.
        "K3" | "K5" => Wall { pane: Pane::Dark, ..SEOUL },
        "K2" if !matches!(&*f.number, "2045" | "2545") => Wall { pane: Pane::Dark, ..SEOUL },
        _ => SEOUL,
    })
}
/// The crew door is across from the desk, but on the left as well in 5124, 6017,
/// 8017 and 1017 of Incheon.
fn hand(f: &TrainSpec) -> f64 {
    if matches!(&*f.code, "K5" | "K6" | "K8" | "Ka") || korean_eye(f).x > 0. { -1. } else { 1. }
}

/// The panel around a rectangular opening.
fn around(m: &CoachMesh, c: f64, s: Surface, outer: UV, x: UV, y: UV, top: f64) {
    m.sheet(LINING, c, s, outer[0], y[0], x[0], top, None);
    m.sheet(LINING, c, s, x[1], y[0], outer[1], top, None);
    m.sheet(LINING, c, s, x[0], y[1], x[1], top, None);
}

pub fn cab_wall(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let Some(wall) = wall(f) else { return };
    // Only the 3710xx end is documented. Keep the old wall on 3719xx.
    let wall = if f.code == "Kh" && m.reversed { KORAIL } else { wall };
    let b = f.floor;
    let z = g.cab_back;
    let w = g.half - 0.112;
    let k = hand(f);
    let at = |d: f64| flat_at(z + d);
    // The cab side of the wall is 40 mm further forward.
    let inside = -0.04;
    let door = k * wall.door;
    let [left, right] = [door - wall.width / 2., door + wall.width / 2.];
    let lintel = b + 1.9;
    let [height, pane_width, pane_height] = wall.window;
    let sill = b + height - pane_height / 2.;
    let head = b + height + pane_height / 2.;
    let edge = pane_width / 2.;
    for (d, c) in [(0., wall.paint), (inside, BACK)] {
        around(m, c, &at(d), [-w, w], [left, right], [b, lintel], g.ceiling);
    }
    // The leaf, with one small window.
    let steel = wall.leaf != Leaf::Painted;
    let skin = if steel { RAIL } else { LINING };
    let colour = if steel { rgb(0xa3a7a8) } else { rgb(0xd9dbda) };
    for (d, skin, colour) in [(-0.012, skin, colour), (inside + 0.006, LINING, BACK)] {
        let leaf = at(d);
        m.sheet(skin, colour, &leaf, left, b, right, sill, None);
        m.sheet(skin, colour, &leaf, left, head, right, lintel, None);
        m.sheet(skin, colour, &leaf, left, sill, door - edge, head, None);
        m.sheet(skin, colour, &leaf, door + edge, sill, right, head, None);
    }
    if wall.leaf == Leaf::Rolled && m.detailed {
        flowers(m, &at(-0.0105), [left + 0.03, right - 0.03], [b + 0.29, lintel - 0.03], [door, b + height, edge + 0.045, pane_height / 2. + 0.045]);
    }
    m.ring(RAIL, STEEL, &at(0.004), door, b + 0.95, wall.width + 0.05, 1.95, 0.012, 0.025);
    let trim = at(-0.008);
    // Lines 6 to 8 have a bright frame around the pane.
    let (rim, tone) = if matches!(&*f.code, "K6" | "K7" | "K8") { (RAIL, STEEL) } else { (RUBBER, rgb(0x23282b)) };
    m.ring(rim, tone, &trim, door, b + height, pane_width + 0.03, pane_height + 0.03, 0.07, 0.03);
    // No glass hides the square opening on this side, so the corners are tighter.
    m.ring(RUBBER, rgb(0x23282b), &at(inside), door, b + height, pane_width + 0.03, pane_height + 0.03, 0.04, 0.03);
    // The pane reaches under the rounded trim, so no corner is left open.
    let glass = at(-0.018);
    match wall.pane {
        Pane::Blind => m.round(LINING, rgb(0xc6cbc8), &glass, door, b + height, pane_width, pane_height, 0.03, 3.),
        Pane::Dark => m.round(RUBBER, rgb(0x14181a), &glass, door, b + height, pane_width, pane_height, 0.03, 3.),
        Pane::Brown => m.round(LINING, rgb(0x5b4c40), &glass, door, b + height, pane_width, pane_height, 0.03, 3.),
    }
    // Looking towards cab 1 from the saloon, the lever runs from the right
    // stile towards the left. The other face and the far cab were not seen.
    // References above include 371006 and 391016 from the corresponding batches.
    let gyeonggang = f.code == "Kh" && f.number == "371012" && !m.reversed;
    let inward = gyeonggang
        || (!m.reversed && matches!((f.code.as_str(), f.number.as_str()), ("Kc", "321017") | ("Kf", "361004") | ("Ki", "391017")));
    for (d, out) in [(-0.012, 0.045), (inside + 0.006, -0.045)] {
        let direction = if inward && out > 0. { -k } else { k };
        let grip = door - direction * (wall.width / 2. - 0.07);
        m.box_(RAIL, STEEL, [grip, b + 0.99, z + d + out * 0.2], [0.05, 0.15, 0.012]);
        m.rod(RAIL, STEEL, [grip, b + 1., z + d + out], [grip + direction * 0.11, b + 1., z + d + out], 0.009, 8., 0.009, true);
        m.rod(RAIL, STEEL, [grip, b + 1., z + d], [grip, b + 1., z + d + out], 0.009, 8., 0.009, true);
    }
    m.sheet(RAIL, STEEL, &at(0.002), -w, b, left, b + 0.05, None);
    m.sheet(RAIL, STEEL, &at(0.002), right, b, w, b + 0.05, None);
    if !m.detailed {
        return;
    }
    for &[from, to, foot, top] in wall.plates {
        let mut ends = [k * from, k * to].map(|x| x.clamp(-w, w));
        ends.sort_by(f64::total_cmp);
        m.sheet(RAIL, STEEL, &at(0.001), ends[0], b + foot, ends[1], b + top, None);
    }
    // The face that carries the hatches.
    let front = z + if wall.cabinet.is_some() { CABINET } else { 0. };
    if let Some([x, width, height]) = wall.cabinet {
        m.box_(LINING, wall.paint, [k * x, b + height / 2., z + CABINET / 2.], [width, height, CABINET]);
    }
    // A single lock halfway up the lower panel. Only the 321017 and
    // 361004 ends were seen. https://blog.naver.com/sedongjae33/223887070555
    // https://blog.naver.com/sedongjae33/223540128991
    let single_lock = match (f.code.as_str(), f.number.as_str(), m.reversed) {
        ("Kc", "321017", false) => Some(-1.),
        ("Kf", "361004", false) => Some(1.),
        _ => None,
    };
    // 391016 and 391911 show both ends of the second batch.
    // https://blog.naver.com/plmokmijn456/223083662702
    let seohae = f.code == "Ki" && f.number == "391017";
    for (i, &[x, y, width, height]) in wall.hatches.iter().enumerate() {
        let x = k * x;
        m.ring(RAIL, SEAM, &flat_at(front + 0.002), x, b + y, width, height, 0.008, 0.005);
        // On 371006 the tall hatch has two left catches about one fifth
        // of its height from either end. The hatch beside the extinguisher
        // has a single right catch. Keep the split upper doors as drawn.
        let catch = |side: f64, level: f64| {
            let lock = x + k * side * (width / 2. - 0.045);
            let y = b + level;
            m.rod(RUBBER, rgb(0x22272a), [lock, y, front + 0.001], [lock, y, front + 0.006], 0.016, 10., 0.016, true);
        };
        if gyeonggang && i == 0 {
            for v in SIDES {
                catch(-1., y + v * 0.30 * height);
            }
            continue;
        }
        if gyeonggang && i == 2 {
            catch(1., y);
            continue;
        }
        if let Some(side) = single_lock.filter(|_| i == 0) {
            catch(side, y);
            continue;
        }
        // Two leaves with a recessed pull alongside the centre seam.
        // Offsets of fasteners and pull are estimates from the photographs.
        let fittings = if seohae && i == 0 {
            Some((0.045, 0.095))
        } else if f.code == "Kh" && !m.reversed && i == 1 {
            Some((0.07, 0.07))
        } else {
            None
        };
        let latch = if let Some((lock, pull)) = fittings {
            let half = height / 2. - 0.005;
            m.sheet(RAIL, SEAM, &flat_at(front + 0.002), x - 0.003, b + y - half, x + 0.003, b + y + half, None);
            m.round(RUBBER, rgb(0x22272a), &flat_at(front + 0.003), x + k * pull, b + y, 0.044, 0.1, 0.006, 2.);
            lock
        } else {
            width / 2. - 0.04
        };
        for v in SIDES {
            let lock = [x + k * latch, b + y + v * (height / 2. - 0.06)];
            m.rod(RAIL, STEEL, [lock[0], lock[1], front + 0.001], [lock[0], lock[1], front + 0.006], 0.012, 10., 0.012, true);
        }
    }
    for &[x, y, width, height] in wall.vents {
        // The leaf of the door lies a little behind the wall.
        let in_door = y < 1.9 && (x - wall.door).abs() < wall.width / 2.;
        let face = if in_door { z - 0.008 } else { z };
        // Four groups of eight slots. The bottom of the 361004 picture
        // cuts them off, so the row count there follows 361001.
        if in_door && y < 0.29 && (single_lock.is_some() || seohae) {
            for dx in [-0.18, -0.06, 0.06, 0.18] {
                for row in 0..8 {
                    let centre = b + y + (row as f64 - 3.5) * height / 8.;
                    m.box_(RUBBER, rgb(0x4a4f51), [k * (x + dx), centre, face], [0.078, 0.011, 0.014]);
                }
            }
            continue;
        }
        let n = js::round(height / 0.03);
        for i in js::range(0., n) {
            m.box_(RUBBER, rgb(0x4a4f51), [k * x, b + y + ((i + 0.5) / n - 0.5) * height, face], [width, 0.011, 0.014]);
        }
    }
    for &[x, y, width, height] in wall.frames {
        m.ring(RAIL, rgb(0xc4c8c8), &at(0.006), k * x, b + y, width + 0.03, height + 0.03, 0.012, 0.018);
        m.sticker(STICKER, PLACARD.label, &at(0.005), k * x, b + y, width, height);
    }
    // A recess with the extinguisher, its red sign above it.
    if let Some([x, y]) = wall.extinguisher {
        let [x, y] = [k * x, b + y];
        extinguisher(m, x, y, front);
        m.sticker(STICKER, PLACARD.extinguisher, &flat_at(front + 0.004), x, y + 0.45, 0.15, 0.15);
    }
    let [x, y] = [k * wall.call[0], b + wall.call[1]];
    m.sticker(STICKER, PLACARD.call, &at(0.004), x, y, 0.17, 0.243);
    if let Some([x, y]) = wall.intercom {
        m.housing(LINING, rgb(0xeeeeea), [k * x, b + y, z + 0.035], [INTERCOM[0], INTERCOM[1], 0.07], 0.012, 'z', 3.);
        m.box_(RUBBER, rgb(0x3a3230), [k * x, b + y + 0.05, z + 0.071], [0.04, 0.05, 0.003]);
    }
    if let Some([x, y]) = wall.bicycle {
        bicycle_sign(m, k * x, b + y, z);
    }
    if let Some([from, to, y]) = wall.rail {
        let [from, to, y, out] = [k * from, k * to, b + y, z + 0.055];
        m.tube(RAIL, STEEL, &[[from, y, z], [from, y, out], [to, y, out], [to, y, z]], 0.014, 8., false);
    }
    // Centre and size of the number of the car.
    let [x, y, width, height] = match &*f.code {
        "Ke" => {
            // The number is at the left of the display of the destination.
            m.box_(RUBBER, rgb(0x171c22), [0., b + 2.09, z + 0.004], [0.68, 0.09, 0.006]);
            m.sticker(MONITOR, GANGWAY, &at(0.009), 0., b + 2.09, 0.66, 0.062);
            [-0.66 * k, 2.09, 0.32, 0.09]
        }
        "Ko" => {
            // On the housing of the display, above its lamps.
            gtx_end_led(m, f, 1., z);
            [0., 2.214, 0.2, 0.062]
        }
        _ => [0., 2.16, 0.32, 0.09],
    };
    m.sticker(MONITOR, SCREEN.car_label, &at(if f.code == "Ko" { 0.077 } else { 0.004 }), x, b + y, width, height);
    m.sticker(STICKER, PLACARD.staff, &at(-0.006), door, b + 1.84, 0.2, 0.08);
}

/// The low relief of a rolled steel sheet, in rows 45 mm apart, around a window
/// given by its centre and half its size.
fn flowers(m: &CoachMesh, face: Surface, x: UV, y: UV, [cx, cy, w, h]: Field) {
    const STEP: f64 = 0.045;
    let rise = STEP * 0.866;
    for row in 0..((y[1] - y[0]) / rise) as usize {
        let v = y[0] + (row as f64 + 0.5) * rise;
        let shift = if row % 2 == 0 { 0.25 } else { 0.75 };
        for column in 0..((x[1] - x[0]) / STEP) as usize {
            let u = x[0] + (column as f64 + shift) * STEP;
            if (u - cx).abs() < w && (v - cy).abs() < h {
                continue;
            }
            let petals: Vec<UV> = (0..6).map(|k| f64::from(k) * TAU / 6.).map(|a| [u + 0.014 * a.cos(), v + 0.014 * a.sin()]).collect();
            m.fill(RAIL, rgb(0xb7bbbb), face, &petals);
        }
    }
}

/// How far the cabinet of Incheon Line 1 stands out.
const CABINET: f64 = 0.17;
const INTERCOM: UV = [0.2, 0.28];
const BICYCLE_SIGN: UV = [0.5, 0.5];

/// A white bicycle on a dark plate over a pale plate with a few lines of text.
fn bicycle_sign(m: &CoachMesh, x: f64, y: f64, z: f64) {
    let [w, h] = [BICYCLE_SIGN[0] / 2., BICYCLE_SIGN[1] / 2.];
    let split = y - 0.03;
    let plate = flat_at(z + 0.004);
    m.sheet(LINING, rgb(0x4a4850), &plate, x - w, split, x + w, y + h, None);
    m.sheet(LINING, rgb(0xd9d7d2), &plate, x - w, y - h, x + w, split, None);
    let white = rgb(0xf2f2ef);
    let front = z + 0.006;
    let hub = y + 0.075;
    for s in SIDES {
        m.ring(LINING, white, &flat_at(front), x + s * 0.085, hub, 0.1, 0.1, 0.05, 0.01);
    }
    // Hubs, pedals, saddle and the head of the fork.
    let [back, fork, pedal, saddle, head] =
        [[-0.085, 0.], [0.085, 0.], [-0.012, 0.], [-0.04, 0.072], [0.058, 0.078]];
    for (a, c) in [(back, pedal), (back, saddle), (pedal, saddle), (pedal, head), (saddle, head), (fork, head)] {
        let at = |p: UV| [x + p[0], hub + p[1], front];
        m.rod(LINING, white, at(a), at(c), 0.0045, 4., 0.0045, false);
    }
    m.box_(LINING, white, [x - 0.044, hub + 0.084, front], [0.045, 0.01, 0.003]);
    m.box_(LINING, white, [x + 0.048, hub + 0.09, front], [0.045, 0.01, 0.003]);
    for (i, length) in [0.3, 0.2, 0.26, 0.34].into_iter().enumerate() {
        let line = y - 0.075 - i as f64 * 0.04;
        m.box_(LINING, rgb(0x6d6a6a), [x - w + 0.05 + length / 2., line, z + 0.005], [length, 0.011, 0.002]);
    }
}

/// Standing in front of a dark recess, `z` being the face of the wall.
pub fn extinguisher(m: &CoachMesh, x: f64, y: f64, z: f64) {
    let face = flat_at(z + 0.003);
    m.round(LINING, rgb(0xa9aba8), &face, x, y, 0.27, 0.66, 0.07, 4.);
    m.ring(LINING, rgb(0xf0f0ec), &flat_at(z + 0.006), x, y, 0.31, 0.7, 0.08, 0.025);
    m.rod(GEL, RED, [x, y - 0.28, z + 0.06], [x, y + 0.13, z + 0.06], 0.058, 14., 0.058, true);
    m.rod(GEL, RED, [x, y + 0.13, z + 0.06], [x, y + 0.18, z + 0.06], 0.058, 14., 0.022, true);
    m.box_(RUBBER, rgb(0x24282a), [x, y + 0.215, z + 0.06], [0.1, 0.05, 0.03]);
}

/// Where the panels of the ceiling begin.
pub fn panels_start(f: &TrainSpec, g: &CarSpace) -> f64 {
    // Behind the glass of the U Line, which leans back this far.
    if f.code == "Kj" && g.shoulder > g.front { g.shoulder + 0.02 } else { g.front }
}
/// Where the lamps and the straps begin. Without a wall they run on almost to
/// the windscreen (61a-8gp20.jpg, 61a-8ui13.jpg, 61a-7d123.jpg).
pub fn ceiling_start(f: &TrainSpec, g: &CarSpace) -> f64 {
    if f.code == "Kj" && g.shoulder > g.front {
        return panels_start(f, g);
    }
    if f.code == "Kg" && g.cab_back - g.front > 1. {
        return HEADER - f.length / 2.;
    }
    if has_front(&f.code) && g.cab_back - g.front > 1. {
        return LAMPS - f.length / 2.;
    }
    if driverless(&f.code) && g.cab_back - g.front > 1. { g.front + 0.95 } else { g.cab_back }
}

/// The front bay of a driverless train: the floor and the lining run on to the
/// windscreen between low white cabinets.
pub fn open_front(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let b = f.floor;
    let nose = -f.length / 2.;
    let from = nose + 0.44;
    let w = g.half - 0.118;
    m.sheet(VINYL, f.deck, &top_at(b + 0.0015), -w, from, w, g.cab_back, None);
    m.sheet(LINING, WALL, &top_at(g.ceiling - 0.012), -w, nose + 0.7, w, g.cab_back + 0.04, None);
    for s in SIDES {
        // Lining over the crew door frame, above and below its window.
        let side = side_at(s * w);
        m.sheet(LINING, WALL, &side, from, b, g.cab_back, b + 0.84, None);
        m.sheet(LINING, WALL, &side, from, b + 1.78, g.cab_back, g.ceiling, None);
        m.box_(LINING, WALL, [s * (w - 0.02), b + (g.ceiling - b) / 2., g.cab_back], [0.07, g.ceiling - b, 0.05]);
    }
    if f.code == "Kg" {
        return dx_front(m, f, g, w);
    }
    light_front(m, f, g);
    front_seats(m, f);
}

/// The desk shut under its cover, in the cars nobody drives.
pub fn covered_desk(m: &CoachMesh, f: &TrainSpec) {
    if f.code == "Kg" { dx_cover(m, f) } else if has_front(&f.code) { light_cover(m, f) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;
    use crate::train::shell::car_space;

    const FLEETS: [&str; 28] = [
        "K1", "K1G", "K2", "K2S", "K2D", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "Ka", "Kb", "Kc", "Kd", "Ke", "KeX",
        "Kf", "Kg", "Kh", "Ki", "Kj", "Kk", "Kl", "Km", "Kn", "Ko",
    ];

    #[test]
    fn only_trains_with_a_driver_have_a_wall() {
        let open: Vec<_> = FLEETS.into_iter().chain(["Kp"]).filter(|c| wall(&get_train_spec(c, None)).is_none()).collect();
        assert_eq!(open, ["Kb", "Kg", "Kj", "Kk", "Kl", "Km", "Kn", "Kp"]);
    }
    #[test]
    fn the_wall_has_one_small_window_and_its_parts_stay_apart() {
        let fleets = FLEETS.into_iter().map(|c| (c, None)).chain([("K1", Some("312014")), ("K1", Some("311047")), ("K1", Some("5111")), ("K2", Some("2045"))]);
        for (code, number) in fleets {
            let f = &get_train_spec(code, number);
            let Some(v) = wall(f) else { continue };
            let g = car_space(f, true);
            let half = g.half - 0.112;
            let [_, w, h] = v.window;
            assert!(w * h < 0.3 && w < v.width - 0.1, "{code}");
            let door = [v.door, 0.95, v.width + 0.05, 1.9];
            let call = [v.call[0], v.call[1], 0.17, 0.243];
            let mut parts: Vec<Field> = [&[door, call], v.hatches].concat();
            parts.extend(v.extinguisher.map(|p| [p[0], p[1], 0.31, 0.7]));
            for p in &parts {
                assert!(p[0].abs() + p[2] / 2. <= half, "{code}: {p:?} leaves the wall of {half}");
                assert!(f.floor + p[1] + p[3] / 2. <= g.ceiling, "{code}: {p:?}");
            }
            parts.extend(v.frames);
            parts.extend(v.intercom.map(|p| [p[0], p[1], INTERCOM[0], INTERCOM[1]]));
            parts.extend(v.bicycle.map(|p| [p[0], p[1], BICYCLE_SIGN[0], BICYCLE_SIGN[1]]));
            for (i, a) in parts.iter().enumerate() {
                for b in &parts[i + 1..] {
                    let apart = (0..2).any(|k| (a[k] - b[k]).abs() >= (a[k + 2] + b[k + 2]) / 2. - 1e-9);
                    assert!(apart, "{code}: {a:?} and {b:?}");
                }
            }
        }
    }
    fn wall_probe(f: &TrainSpec, reversed: bool) -> impl Fn(f64, f64, f64) -> bool + '_ {
        partition_probe(f, reversed, true)
    }
    fn partition_probe(f: &TrainSpec, reversed: bool, detailed: bool) -> impl Fn(f64, f64, f64) -> bool + '_ {
        let g = car_space(f, true);
        let m = CoachMesh::new(detailed, false, reversed);
        cab_wall(&m, f, &g);
        let body = m.take().body;
        move |x: f64, y: f64, z: f64| body.vertices.iter().any(|v| {
            let [a, b, c] = v.position.map(f64::from);
            (a - x).abs() < 0.001 && (b - f.floor - y).abs() < 0.001 && (c - g.cab_back - z).abs() < 0.001
        })
    }
    #[test]
    fn the_lever_points_left_only_from_the_documented_saloons() {
        for (code, number, right, left) in
            [("Kc", "321017", 1.23, 0.83), ("Kf", "361004", 1.23, 0.83), ("Kh", "371012", 1.19, 0.77), ("Ki", "391017", 1.19, 0.77)]
        {
            let mut f = get_train_spec(code, None);
            assert_eq!(f.number, number);
            let w = wall(&f).unwrap();
            assert!(right + 0.025 < w.door + w.width / 2.);
            assert!(1.065 < w.window[0] - w.window[2] / 2. - 0.015);
            for reversed in [false, true] {
                for detailed in [false, true] {
                    let has = partition_probe(&f, reversed, detailed);
                    for (x, sign, saloon, cab) in [(right, -1., !reversed, false), (left, 1., reversed, true)] {
                        let tip = x + sign * 0.11;
                        assert_eq!(has(x, 1., 0.033), saloon, "{code} pivot");
                        assert_eq!(has(tip, 1., 0.033), saloon, "{code} tip");
                        assert_eq!(has(x, 1., -0.079), cab, "{code} cab pivot");
                        assert_eq!(has(tip, 1., -0.079), cab, "{code} cab tip");
                    }
                }
            }
            // A different unit of the same fleet does not inherit this fitting.
            f.number = "000000".into();
            let has = wall_probe(&f, false);
            assert!(has(left, 1., 0.033) && !has(right, 1., 0.033));
        }
    }
    #[test]
    fn the_tall_and_lower_hatches_follow_cab_one_of_gyeonggang_only() {
        for (code, number) in [("Kh", None), ("Kd", None), ("K1", Some("5111"))] {
            let f = get_train_spec(code, number);
            for reversed in [false, true] {
                let observed = code == "Kh" && !reversed;
                let has = wall_probe(&f, reversed);
                for (x, y) in [(-1.165, 0.358), (-1.165, 1.042), (0.195, 0.46)] {
                    assert_eq!(has(x, y, 0.006), observed, "{code} at {x}, {y}");
                }
                for (x, y) in [(-0.65, 0.19), (-0.65, 1.21), (0.2, 0.2), (0.2, 0.72)] {
                    assert_eq!(has(x, y, 0.006), !observed, "{code} at {x}, {y}");
                }
            }
        }
    }
    #[test]
    fn gyeonggang_cab_one_has_a_split_hatch_and_four_banks_of_slots() {
        let f = get_train_spec("Kh", None);
        assert_eq!(f.number, "371012");
        let w = wall(&f).unwrap();
        assert_eq!(w.vents.len(), 4);
        let mut edge = w.door - w.width / 2.;
        for &[x, y, width, height] in w.vents {
            assert!(x - width / 2. > edge);
            edge = x + width / 2.;
            assert!(y - height / 2. > 0.05 && y + height / 2. < 0.29);
        }
        assert!(edge < w.door + w.width / 2.);
        for reversed in [false, true] {
            let present = wall_probe(&f, reversed);
            let [x, y, _, h] = w.hatches[1];
            assert_eq!(present(x - 0.003, y - h / 2. + 0.005, 0.002), !reversed);
            assert_eq!(present(x + 0.07 + 0.022, y + 0.044, 0.003), !reversed);
            for &[x, y, width, height] in w.vents {
                for row in 0..6 {
                    let base = y + (row as f64 - 2.5) * height / 6. - 0.0055;
                    assert_eq!(present(x - width / 2., base, -0.001), !reversed);
                }
            }
        }
        for (code, number) in [("Kd", None), ("K1", Some("5111"))] {
            let old = wall(&get_train_spec(code, number)).unwrap();
            assert_eq!(old.vents, KORAIL.vents);
            assert_eq!(old.hatches, KORAIL.hatches);
        }
    }
    #[test]
    fn the_inspection_locks_and_slots_follow_the_documented_cab_ends() {
        for (code, side) in [("Kc", -1.), ("Kf", 1.), ("Ki", 0.)] {
            let f = get_train_spec(code, None);
            let wall = wall(&f).unwrap();
            let [x, y, w, h] = wall.hatches[0];
            for reversed in [false, true] {
                let present = wall_probe(&f, reversed);
                let both = code == "Ki";
                if both {
                    assert!(present(x - 0.003, y - h / 2. + 0.005, 0.002));
                    assert!(present(x + 0.095 + 0.022, y + 0.044, 0.003));
                    assert!(present(x + 0.045, y + h / 2. - 0.06, 0.006));
                } else {
                    assert_eq!(present(x + side * (w / 2. - 0.045), y, 0.006), !reversed);
                    assert_eq!(present(x + w / 2. - 0.04, y + h / 2. - 0.06, 0.006), reversed);
                }
                for dx in [-0.18, -0.06, 0.06, 0.18] {
                    for row in 0..8 {
                        let base = 0.185 + (row as f64 - 3.5) * 0.17 / 8. - 0.0055;
                        assert_eq!(present(wall.door + dx - 0.039, base, -0.001), both || !reversed, "{code} {dx} {row}");
                    }
                }
            }
        }
    }
    #[test]
    fn the_extinguisher_is_missing_only_where_the_pillars_hold_it() {
        let missing: Vec<_> = FLEETS
            .into_iter()
            .filter(|c| wall(&get_train_spec(c, None)).is_some_and(|w| w.extinguisher.is_none()))
            .collect();
        assert_eq!(missing, ["Ko"]);
    }
    #[test]
    fn the_crew_door_is_across_from_the_driver() {
        for (code, side) in [("K2", 1.), ("K7", -1.), ("K9", -1.), ("Kh", 1.), ("Ke", 1.), ("K5", -1.), ("K4", 1.), ("K6", -1.), ("K8", -1.), ("Ka", -1.), ("Kc", 1.)] {
            assert_eq!(hand(&get_train_spec(code, None)), side, "{code}");
        }
    }
}
