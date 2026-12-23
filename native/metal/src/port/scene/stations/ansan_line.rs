//! `src/scene/stations/ansan-line.ts`.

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
