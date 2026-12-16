//! Dasan and Jangja Lake Park: omit the generic aisle posts and their
//! nameplates, keeping the station shell, lighting and freestanding benches.
//! https://commons.wikimedia.org/wiki/File:Dasan_station_platform.jpg
//! https://commons.wikimedia.org/wiki/File:Jangja_Lake_Park_station_platform.jpg
use super::{Route, Stop};

pub(super) fn matches(route: &Route, stop: &Stop) -> bool {
    route.code == "K8" && matches!(stop.code.as_str(), "805" | "808")
}
