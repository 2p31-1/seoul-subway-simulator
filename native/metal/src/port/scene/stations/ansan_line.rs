//! `src/scene/stations/ansan-line.ts`.
use crate::course::{Course, Platform};
use crate::material::WEB_LOOK;
use crate::scene::way::gap_at;

/// Line 4 and the Suin-Bundang Line call at the same eight stations between
/// Hanyang University at Ansan and Oido. Roofs, floors and fronts are read
/// once under the number of line 4.
pub fn station_key<'a>(route: &'a str, code: &'a str) -> (&'a str, &'a str) {
    let shared = match code {
        _ if route != "Kd" => None,
        "K251" => Some("449"),
        "K252" => Some("450"),
        "K253" => Some("451"),
        "K254" => Some("452"),
        "K255" => Some("453"),
        "K256" => Some("454"),
        "K257" => Some("455"),
        "K258" => Some("456"),
        _ => None,
    };
    shared.map_or((route, code), |code| ("K4", code))
}

/// The painted line over the screen doors at one `edge` of these stations. `s` points
/// from the track to the platform. Orange at the doors that are only for the Suin-Bundang
/// Line, the outer faces of Hanyang University at Ansan (#5765, #18493, #350), and on both
/// faces of the island of Oido for the trains to Seoul (#374, #5105, #4622). Blue on the
/// other island there (#18776, #24628) and at the six stations between (#7409, #7414,
/// #6201, #6199, #6690, #18775).
pub fn door_line(c: &Course, st: &Platform, [edge, s]: [f64; 2]) -> Option<u32> {
    const BLUE: u32 = 0x4faacf;
    const ORANGE: u32 = 0xeda22c;
    let (line, code) = station_key(&c.line.code, &st.stop.code);
    if WEB_LOOK || line != "K4" || !("449"..="456").contains(&code) {
        return None;
    }
    let off = edge - gap_at(c, st.d) / 2.;
    let orange = match code {
        // The platform lies between this track and the middle.
        "449" => off * s < 0.,
        // The up roads lie on the right of someone who looks towards Oido.
        "456" => off * c.layout_sign(st.d) * c.dir > 0.,
        _ => false,
    };
    Some(if orange { ORANGE } else { BLUE })
}
