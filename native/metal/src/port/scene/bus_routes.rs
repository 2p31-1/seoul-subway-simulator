//! src/scene/bus-routes.ts
use crate::js;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Deserialize, PartialEq)]
pub struct BusStop {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub x: f64,
    pub z: f64,
    pub blue: Vec<String>,
    pub green: Vec<String>,
}
#[derive(Deserialize)]
struct Data {
    #[serde(deserialize_with = "entries")]
    routes: Vec<(String, Vec<String>)>,
    stops: Vec<BusStop>,
}
/// The order of `Object.entries`: keys that are array indices come first, in
/// ascending order, and the others keep their place in the file.
fn entries<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<(String, Vec<String>)>, D::Error> {
    struct Entries;
    impl<'de> serde::de::Visitor<'de> for Entries {
        type Value = Vec<(String, Vec<String>)>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("an object")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut list = vec![];
            while let Some(entry) = map.next_entry()? {
                list.push(entry);
            }
            Ok(list)
        }
    }
    let mut list = from.deserialize_map(Entries)?;
    let index = |key: &str| key.parse::<u32>().ok().filter(|n| *n < u32::MAX && n.to_string() == key);
    list.sort_by_key(|(key, _)| index(key).map_or((1, 0), |n| (0, n)));
    Ok(list)
}
static DATA: LazyLock<Data> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../../../src/seoul/bus-stops.json")).unwrap());
static CELLS: LazyLock<HashMap<i64, Vec<&'static BusStop>>> = LazyLock::new(|| {
    let mut cells = HashMap::<i64, Vec<&BusStop>>::new();
    for stop in &DATA.stops {
        cells.entry(key(cell(stop.x), cell(stop.z))).or_default().push(stop);
    }
    cells
});
/// `Object.entries(busTerminals)`.
pub fn bus_terminals() -> &'static [(String, Vec<String>)] {
    &DATA.routes
}
fn key(ix: i64, iz: i64) -> i64 {
    ix * 65536 + iz
}
fn cell(n: f64) -> i64 {
    js::floor(n / 250.) as i64
}
fn squared(stop: &BusStop, x: f64, z: f64) -> f64 {
    (stop.x - x) * (stop.x - x) + (stop.z - z) * (stop.z - z)
}

pub fn nearby_bus_stops(x: f64, z: f64, radius: f64) -> Vec<&'static BusStop> {
    if !(x + z + radius).is_finite() || radius < 0. {
        return vec![];
    }
    if radius > 2000. {
        return DATA.stops.iter().filter(|stop| squared(stop, x, z) <= radius * radius).collect();
    }
    let mut found = vec![];
    for i in cell(x - radius)..=cell(x + radius) {
        for j in cell(z - radius)..=cell(z + radius) {
            let stops = CELLS.get(&key(i, j)).into_iter().flatten();
            found.extend(stops.filter(|stop| squared(stop, x, z) <= radius * radius));
        }
    }
    found
}

// The stop and its listed routes are from Seoul. The choice of vehicle for
// a nearby road is a scenery estimate, not a tracked bus or a route trace.
pub fn get_bus_route(x: f64, z: f64, blue: bool, seed: f64) -> Option<&'static str> {
    let routes = |stop: &'static BusStop| if blue { &stop.blue } else { &stop.green };
    let mut nearest = None;
    let mut best = 240. * 240.;
    for stop in nearby_bus_stops(x, z, 240.) {
        if routes(stop).is_empty() {
            continue;
        }
        let distance = squared(stop, x, z);
        if distance <= best {
            nearest = Some(stop);
            best = distance;
        }
    }
    let routes = routes(nearest?);
    let index = js::abs(js::trunc(seed)) % routes.len() as f64;
    // A seed that is not a number picks nothing, as in the original.
    if index.is_nan() { None } else { Some(&routes[index as usize]) }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::oracle::Value;

    pub fn stops(input: &Value) -> Value {
        let one = |p: &Value| {
            let [x, z, radius, seed] = [0, 1, 2, 3].map(|i| p[i].num());
            let ids = nearby_bus_stops(x, z, radius).iter().map(|s| s.id.as_str()).collect::<Vec<_>>();
            Value::List(vec![ids.into(), get_bus_route(x, z, true, seed).into(), get_bus_route(x, z, false, seed).into()])
        };
        Value::List(input.list().iter().map(one).collect())
    }
    pub fn terminals() -> Value {
        let one = |(route, ends): &(String, Vec<String>)| {
            Value::List(vec![route.into(), ends.iter().map(String::as_str).collect::<Vec<_>>().into()])
        };
        Value::List(bus_terminals().iter().map(one).collect())
    }
}
