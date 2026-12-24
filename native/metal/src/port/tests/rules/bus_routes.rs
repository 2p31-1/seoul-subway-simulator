use seoul_port::scene::bus_routes::{BusStop, bus_terminals, get_bus_route, nearby_bus_stops};
use std::collections::{HashMap, HashSet};

fn all() -> Vec<&'static BusStop> {
    nearby_bus_stops(0., 0., 1e6)
}
fn digits(text: &str, count: std::ops::RangeInclusive<usize>) -> bool {
    count.contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit())
}

#[test]
fn stops_keep_their_numbers_lane_types_and_routes() {
    let terminals: HashMap<_, _> = bus_terminals().iter().map(|(number, ends)| (number.as_str(), ends)).collect();
    let (mut seen, mut colors) = (HashSet::new(), HashMap::new());
    for stop in all() {
        assert!(digits(&stop.id, 5..=5) && seen.insert(&stop.id), "{}", stop.id);
        assert!(["중앙차로", "일반차로", "가로변시간", "가로변전일"].contains(&&*stop.kind), "{}", stop.kind);
        assert!(!stop.name.is_empty() && stop.blue.len() + stop.green.len() > 0);
        assert!(nearby_bus_stops(stop.x, stop.z, 0.).iter().any(|s| s.id == stop.id));
        for (kind, routes) in [("blue", &stop.blue), ("green", &stop.green)] {
            assert!(routes.is_sorted_by(|a, b| a < b), "{}", stop.id);
            for number in routes {
                assert!(digits(number, 3..=4), "{number}");
                assert_eq!(*colors.entry(number.as_str()).or_insert(kind), kind, "{number}");
                let ends = terminals[number.as_str()];
                assert!(ends.len() == 2 && ends.iter().all(|end| !end.is_empty()), "{number}");
            }
        }
    }
    assert!(!seen.is_empty());
    assert_eq!(colors.len(), terminals.len());
    assert_eq!((colors["040"], colors["0017"], colors["8146"]), ("blue", "green", "blue"));
    // An airport service.
    assert!(!colors.contains_key("6001"));
}

#[test]
fn neighbouring_stops_stay_apart_across_tiles_and_the_river() {
    let (x, z) = ((126.943811 - 126.978) * 88400., (37.566 - 37.513733) * 110990.);
    let stop = nearby_bus_stops(x, z, 1.)[0];
    assert_eq!((&*stop.id, &*stop.name, &*stop.kind), ("20011", "노량진역", "중앙차로"));
    assert_eq!(stop.blue, ["150", "360", "507", "605", "640"]);
    assert_eq!(stop.green, ["5531", "6211", "6411", "8641"]);
    let mut near: Vec<_> = nearby_bus_stops(x, z, 90.).into_iter().filter(|s| s.name == "노량진역").map(|s| &*s.id).collect();
    near.sort_unstable();
    assert_eq!(near, ["20011", "20012"]);
    let ends = &bus_terminals().iter().find(|(number, _)| number == "605").unwrap().1;
    assert_eq!(*ends, ["강서공영차고지.개화역", "서울역.후암동"]);
}

#[test]
fn numbers_come_from_the_closest_stop_and_are_stable_for_a_lane() {
    assert_eq!(get_bus_route(-15913.9, -1356.3, true, 1.), Some("605"));
    assert_eq!(get_bus_route(-15913.9, -1356.3, true, 4.), Some("605"));
    assert_eq!(get_bus_route(-1315.3, 4656., false, 0.), Some("0017"));
    assert_eq!(get_bus_route(6703.3, 2284.2, false, 1.), Some("2224"));
    assert_eq!(get_bus_route(6703.3, 2284.2, true, 1.), None);
    assert_eq!(get_bus_route(40000., 40000., false, 2.), None);
    assert!(nearby_bus_stops(0., 0., -10.).is_empty());
}
