use super::*;
use std::sync::OnceLock;

fn catalog() -> (&'static [Route], &'static MapData) {
    static CATALOG: OnceLock<(Vec<Route>, MapData)> = OnceLock::new();
    let (routes, data) = CATALOG.get_or_init(|| {
        let routes = Route::catalog();
        let data = MapData::new(&routes);
        (routes, data)
    });
    (routes, data)
}

fn course(code: &str, dir: i32) -> (&'static Route, &'static MapCourse) {
    let (routes, data) = catalog();
    let i = routes
        .iter()
        .position(|r| r.code == code && r.dir == dir)
        .unwrap();
    (&routes[i], &data.courses[i])
}

#[test]
fn projected_network_covers_every_direction_and_layer() {
    let (routes, data) = catalog();
    assert_eq!(data.roads.len(), 4);
    for layer in &data.roads {
        assert!(!layer.is_empty());
        assert!(
            layer
                .iter()
                .all(|line| line.len() >= 2 && line.iter().all(|p| p.is_finite()))
        );
    }
    for (r, c) in routes.iter().zip(&data.courses) {
        assert_eq!(r.stops.len(), c.stations.len());
        assert_eq!(r.stops.len(), c.transfers.len());
        assert!(c.path_d.windows(2).all(|d| d[0] < d[1]));
        let overview = c.path_at_zoom(0.01);
        assert_eq!(overview.first(), c.path.first());
        assert_eq!(overview.last(), c.path.last());
        assert!(overview.len() < c.path_at_zoom(0.1).len());
        for (s, centre) in r.stops.iter().zip(&c.stations) {
            // The map pin lies between directional markers, not necessarily on the rail.
            assert!(
                c.position(s.d).distance(*centre) < 180.,
                "{} {}",
                r.code,
                s.name
            );
        }
        for pair in c.chainage.windows(2) {
            assert!((pair[1].1 - pair[0].1).signum() == r.dir as f32);
        }
        let (first, last) = (c.path[0], *c.path.last().unwrap());
        let (start, end) = if r.dir == 1 {
            (first, last)
        } else {
            (last, first)
        };
        assert!(c.position(-100.).distance(start) < 0.02);
        assert!(c.position(r.length + 100.).distance(end) < 0.02);
    }
}

#[test]
fn reverse_position_uses_each_legs_chainage_and_follows_bends() {
    let mut c = MapCourse {
        path: vec![
            Vec2::ZERO,
            Vec2::X * 10.,
            Vec2::splat(10.),
            Vec2::new(20., 10.),
        ],
        path_d: vec![0., 10., 20., 30.],
        chainage: vec![(0., 30.), (5., 20.), (45., 0.)],
        stations: vec![],
        transfers: vec![],
        branches: vec![],
        overview: vec![],
    };
    assert_eq!(c.position(2.5), Vec2::new(15., 10.));
    assert_eq!(c.position(25.), Vec2::X * 10.);
    c.chainage = vec![(0., 0.), (40., 20.), (45., 30.)];
    assert_eq!(c.position(20.), Vec2::X * 10.);
}

#[test]
fn repeated_visits_are_not_collapsed() {
    for dir in [1, -1] {
        let (_, circle) = course("K2", dir);
        assert_eq!(circle.stations.first(), circle.stations.last());
        assert!(circle.overview.len() > 10);
        let (r, loop_line) = course("K6", dir);
        let visits: Vec<_> = r
            .stops
            .iter()
            .enumerate()
            .filter(|(_, s)| s.name == "응암")
            .map(|(i, _)| loop_line.stations[i])
            .collect();
        assert_eq!(visits.len(), 2);
        assert!(visits[0].distance(visits[1]) > 10.);
    }
}

#[test]
fn links_select_physical_branches_and_served_interchanges() {
    let (routes, _) = catalog();
    let links = |key, name| {
        let (r, c) = course(key, -1);
        let i = r.stops.iter().position(|s| s.name == name).unwrap();
        c.transfers[i]
            .iter()
            .map(|&j| routes[j].code.as_str())
            .collect::<Vec<_>>()
    };
    assert!(links("K1", "서울역").contains(&"KcS"));
    assert!(links("K4", "총신대입구").contains(&"K7"));
    assert!(!links("K2", "신촌").contains(&"KcS"));
    assert!(!links("K5", "양평").contains(&"Kc"));
    assert!(links("K9", "샛강").contains(&"Kn"));
    assert!(links("K9X", "샛강").is_empty());
    assert!(course("K9", 1).1.branches.is_empty());
    assert!(course("K9X", -1).1.branches.is_empty());
    let (_, main) = course("K5", -1);
    assert_eq!(main.branches.len(), 1);
    let branch = &routes[main.branches[0]];
    assert_eq!((&*branch.code, branch.dir), ("K5M", 1));
}
