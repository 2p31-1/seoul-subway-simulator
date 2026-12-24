use seoul_port::train::saloon_profile::SeatKind::{Maternity, Priority, Regular};
use seoul_port::train::saloon_profile::seat_kind_of;
use seoul_port::train::seated_load::{Person, SeatPlan, Stock, occupied_seats, priority_plan, seat_density, seat_plan};

const KG: Stock = Stock { code: "Kg", number: "D017" };
fn take(mut plan: SeatPlan, n: usize) -> Vec<Option<Person>> {
    (0..n).map(|_| plan.next(true)).collect()
}
fn taken(seats: &[Option<Person>]) -> usize {
    seats.iter().flatten().count()
}

#[test]
fn riders_start_at_the_ends_and_then_take_the_widest_gap() {
    for count in [3, 6, 7, 8, 15] {
        // Snapshots with exactly one new rider each.
        let mut old: Vec<usize> = vec![];
        for step in 0..=100 {
            let seats = take(seat_plan(2., f64::from(step) / 100., count as f64, 1., None), count);
            assert!(old.iter().all(|i| seats[*i].is_some()));
            let Some(j) = (0..count).find(|k| seats[*k].is_some() && !old.contains(k)) else { continue };
            if old.is_empty() {
                assert!(j == 0 || j == count - 1);
            } else {
                let gap = |i: usize| old.iter().map(|k| k.abs_diff(i)).min().unwrap();
                assert_eq!(gap(j), (0..count).map(gap).max().unwrap());
            }
            old.push(j);
        }
        assert_eq!(old.len(), count);
    }
}

#[test]
fn ends_fill_on_both_sides_before_the_middle() {
    let seats = take(seat_plan(1., 0.2, 7., 6., None), 42);
    assert!(taken(&seats) > 0);
    for (i, seat) in seats.iter().enumerate() {
        assert!(seat.is_none() || i % 7 == 0 || i % 7 == 6, "{i}");
    }
    assert_ne!(seats, take(seat_plan(2., 0.2, 7., 6., None), 42));
}

#[test]
fn capacity_order_and_the_display_agree_for_every_kind_of_car() {
    let cars = [
        ("K1", "312025", 7, 6),
        ("K2", "2045", 6, 6),
        ("K3", "3001", 6, 6),
        ("K5", "5101", 6, 6),
        ("K7", "7062", 7, 6),
        ("K9", "9017", 7, 6),
        ("Ko", "A017", 7, 4),
        ("Ke", "1001", 6, 6),
    ];
    for (code, number, count, banks) in cars {
        let (spec, n) = (Stock { code, number }, count * banks);
        for car in 0..6 {
            let plan = |density| take(seat_plan(f64::from(car), density, count as f64, banks as f64, Some(spec)), n);
            let (full, low) = (plan(1.), plan(0.29));
            assert_eq!(taken(&full), n - 2, "{code}");
            assert_eq!(taken(&low) as f64, occupied_seats(f64::from(car), 0.29, n as f64, Some(spec), Some(count as f64)), "{code}");
            for i in 0..n {
                let (j, side) = (i / count, banks / 2);
                let mid = ((j % side) as f64 - (side as f64 - 1.) / 2.) * 5.;
                let kind = seat_kind_of(code, number, if j < side { -1. } else { 1. }, mid, (i % count) as f64, false);
                assert_eq!(full[i].is_some(), kind == Regular, "{code} {i}");
                assert!(low[i].is_none() || low[i] == full[i], "{code} {i}");
            }
        }
    }
}

#[test]
fn the_first_car_of_kg_has_the_known_riders_and_empty_places() {
    let plans = [0.3, 1.].map(|d| {
        let mut regular = seat_plan(0., d, 7., 6., Some(KG));
        let mut mixed = priority_plan(0., d, 7., 6., Some(KG));
        let mut end = priority_plan(0., d, 3., 2., None);
        (0..48)
            .map(|i| {
                let person = regular.next(true);
                let senior = if i < 42 { mixed.next(true) } else { end.next(true) };
                match (person, senior) {
                    (Some(p), _) => ((p.style as usize + if i >= 21 { 2 } else { 0 } + i % 7) % 8).to_string(),
                    (_, Some(s)) => (8 + s.style as usize % 2).to_string(),
                    _ => "-".into(),
                }
            })
            .collect::<String>()
    });
    assert_eq!(plans.to_vec(), include_str!("kg-seating.txt").lines().collect::<Vec<_>>());
}

#[test]
fn kg_mirrors_the_priority_pair_on_each_long_bank() {
    let regular = take(seat_plan(0., 1., 7., 6., Some(KG)), 42);
    let priority = take(priority_plan(0., 1., 7., 6., Some(KG)), 42);
    for i in 0..42 {
        let side = if i < 21 { -1. } else { 1. };
        let mid = ((i / 7 % 3) as f64 - 1.) * 5.;
        let left = if side < 0. { 6 - i % 7 } else { i % 7 };
        let kind = match left {
            2.. => Regular,
            0 if mid == 0. => Maternity,
            _ => Priority,
        };
        assert_eq!(seat_kind_of(KG.code, KG.number, side, mid, (i % 7) as f64, false), kind, "{i}");
        assert_eq!(regular[i].is_some(), kind == Regular, "{i}");
        assert!(priority[i].is_none() || kind == Priority, "{i}");
    }
    assert_eq!(occupied_seats(0., 1., 42., Some(KG), None), 30.);
    assert_eq!(taken(&priority), 6);
    for plan in [seat_plan, priority_plan] {
        let [low, high] = [0.4, 0.8].map(|d| take(plan(0., d, 7., 6., Some(KG)), 42));
        assert!(taken(&low) > 0);
        assert!(low.iter().zip(&high).all(|(a, b)| a.is_none() || a == b));
    }
}

#[test]
fn hiding_a_seat_moves_nobody_and_short_banks_have_their_own_plan() {
    let normal = take(seat_plan(0., 1., 7., 6., None), 42);
    let mut next = seat_plan(0., 1., 7., 6., None);
    assert_eq!(next.next(false), None);
    assert!(normal[1..].iter().all(|seat| next.next(true) == *seat));
    assert_eq!(next.next(true), None);
    let short = |density| take(priority_plan(0., density, 3., 4., None), 12);
    let priority = short(1.);
    assert!((1..12).contains(&taken(&priority)));
    assert_eq!(priority, short(1.));
    assert_eq!(taken(&short(0.)), 0);
}

#[test]
fn demand_runs_through_midnight_and_rises_near_busy_interchanges() {
    let at = |hour| seat_density(hour, "", 0.);
    assert_eq!(at(25.5), at(1.5));
    assert_eq!(at(-0.5), at(23.5));
    assert!((at(23.999) - at(0.)).abs() < 0.001);
    assert!(at(8.) > at(7.5) && at(7.5) > at(7.));
    assert!(at(18.) > at(13.) && at(13.) > at(23.));
    assert!(seat_density(12., "여의도", 1.) > seat_density(12., "여의도", 0.));
    assert!(seat_density(12., "여의도", 0.) > seat_density(12., "연천", 0.));
    for t in 0..=192 {
        for place in ["연천", "시청", "양재", ""] {
            assert!((0. ..=1.).contains(&seat_density(f64::from(t) / 8., place, 3.)));
        }
    }
}
