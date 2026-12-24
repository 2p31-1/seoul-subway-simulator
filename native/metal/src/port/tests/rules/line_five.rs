use seoul_port::train::fleet::get_train_spec;
use seoul_port::train::line5::{line_five_bench, line_five_car, line_five_collector, line_five_lead, line_five_seats as seats};

#[test]
fn set_501_keeps_its_cars_when_a_service_reverses() {
    for (key, destination) in [("K5", "하남검단산"), ("K5M", "마천")] {
        let spec = get_train_spec(key, None);
        let route = ["방화", "천호", "강동", destination];
        assert_eq!((&*spec.number, &*spec.series, spec.count), ("5101", "5000", 8.));
        assert_eq!(line_five_lead(&route, &route, destination), "5101");
        assert_eq!(line_five_lead(&route, &[], "방화"), "5001");
        assert_eq!(line_five_lead(&route, &[destination, "강동", "천호"], "천호"), "5001");
        let reverse = get_train_spec(key, Some("5001"));
        let numbers: Vec<_> = (0..8).map(|i| line_five_car(&spec.number, f64::from(i))).collect();
        assert_eq!(numbers, ["5101", "5201", "5301", "5401", "5501", "5601", "5701", "5001"]);
        for (i, car) in numbers.into_iter().enumerate() {
            let (here, there) = (i as f64, 7. - i as f64);
            assert_eq!(car, line_five_car(&reverse.number, there));
            assert_eq!(line_five_collector(&spec.number, here), i == 1 || i == 5);
            assert_eq!(line_five_collector(&reverse.number, there), i == 1 || i == 5);
        }
    }
    assert_eq!(get_train_spec("K6", None).number, "6017");
    assert_eq!(get_train_spec("K1", Some("311047")).number, "311047");
}

#[test]
fn six_seat_bays_stay_clear_of_the_door_pockets_and_keep_the_wider_end_seats() {
    let spec = get_train_spec("K5", None);
    for (j, doors) in spec.doors.windows(2).enumerate() {
        let (a, b) = (doors[0] + spec.door_width / 2. + 0.111, doors[1] - spec.door_width / 2. - 0.111);
        let bench = line_five_bench(a, b, 1.);
        assert_eq!(bench.len(), 6);
        assert!(bench[0].from > a && bench[5].to < b);
        for (i, seat) in bench.iter().enumerate() {
            let pink = j == 1 && (i == 0 || i == 5);
            let (width, color) = match (pink, j) {
                (true, _) => (0.53, seats::PREGNANT),
                (_, 1) => (0.48, seats::ACCESSIBLE),
                _ => (0.48, seats::ORDINARY),
            };
            assert!((seat.to - seat.from - width).abs() < 1e-8, "{j} {i}");
            assert_eq!(seat.color, color, "{j} {i}");
        }
    }
    let end: Vec<_> = line_five_bench(7.85, 9.62, 1.).iter().map(|s| s.color).collect();
    assert_eq!(end, [seats::PRIORITY; 3]);
}
