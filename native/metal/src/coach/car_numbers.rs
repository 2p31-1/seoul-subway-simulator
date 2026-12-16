//! Per-car fleet numbers. The nose, trailer and motor meshes are shared by
//! several cars (the trailing cab is the nose turned round), so anything that
//! differs from car to car is drawn here into one small mesh per car.
//!
//! Korail six-digit numbers put the car's place in the set in the fourth
//! digit: set 25 of the 312000 class runs 312025 … 312925, both Tc at 0 and 9.
use super::{
    Mesh, Plane, Route, SIDES, Vec3, door_centres, family, model, nose_badge, shell_scale, v,
};

struct Formation {
    /// Fourth-digit place of each car, in set order from the zero end.
    places: &'static [u8],
    /// The zero end leads on direction 1. False when the zero end is the
    /// direction -1 terminus (it then trails on direction 1).
    zero_leads_dir1: bool,
}

// Only formations with a source. Anything else keeps the representative number
// on both end cars, as before.
fn formation(code: &str, cars: usize) -> Option<Formation> {
    let (places, zero_leads_dir1): (&'static [u8], bool) = match (code, cars) {
        // 312000 class, ten-car sets; 0 (car 1) is the south end. A
        // Soyosan-bound train has 312025 (car 1) trailing (youtu.be/T60x14eSzK0
        // 0:43). K1, K1S and K1D direction 1 all run south, so 0 leads.
        // The four-car K1G is a game-only short set: it is not the first four
        // cars of 312x25, so it gets no formation and no invented numbers.
        (c, 10) if c.starts_with("K1") => (&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], true),
        // ko.wikipedia 321000 class set tables: eight cars 0–6 and 9, with 0 at
        // the Munsan end. Kc direction 1 leaves Munsan, so 0 trails.
        ("Kc", 8) => (&[0, 1, 2, 3, 4, 5, 6, 9], false),
        // ko.wikipedia 361000 set table; 0 is the Cheongnyangni end, read
        // from video titles and front numbers (medium confidence): a
        // Sangbong-bound train led by 361004 (youtu.be/Gy1yi9CSsdo 0:15), a
        // Chuncheon-bound one led by 361904 (youtu.be/MMAHXm1kXwU 0:32). Kf and
        // KfG direction 1 run to Chuncheon, so 0 trails.
        ("Kf", 8) => (&[0, 1, 2, 3, 4, 5, 6, 9], false),
        // ko.wikipedia 371000 set table; 0 is the Yeoju end: a Yeoju-bound
        // train has 371912 trailing (youtu.be/7taxhseRU9c 0:30). Kh direction 1
        // runs to Yeoju, so 0 leads.
        ("Kh", 4) => (&[0, 1, 2, 9], true),
        // ko.wikipedia 351000 set table; 0 is the Suwon/Incheon end (Guryong,
        // youtu.be/BdSlHxDhdy8 0:46: last car of a Wangsimni train is 351017).
        // Kd direction 1 runs towards Incheon, so 0 leads. Car labels count
        // from 0 as well: 351417 is car 5 and 351917 car 6.
        ("Kd", 6) => (&[0, 1, 2, 3, 4, 9], true),
        // ko.wikipedia 391000 set table; 0 is the Wonsi end (youtu.be/UHSn_NMgGgQ
        // 0:17 a Daegok train led by 391917, 0:32 391017 trailing). Ki
        // direction 1 runs towards Wonsi, so 0 leads.
        ("Ki", 4) => (&[0, 1, 2, 9], true),
        _ => return None,
    };
    debug_assert_eq!(places.len(), cars);
    Some(Formation {
        places,
        zero_leads_dir1,
    })
}

/// Representative number of the route's stock, as shown on the leading cab.
fn representative(code: &str, route: &Route) -> &'static str {
    if code == "Ke" && route.dir < 0 {
        return "2123";
    }
    model(code, route.color).number
}

/// The car's place in the set (the fourth digit), when it is evidenced.
/// The game-only K1G shuttle has no formation, so no real car positions.
pub fn place(code: &str, route: &Route, car: usize) -> Option<u8> {
    set_place(family(code), route, car)
}
fn set_place(code: &str, route: &Route, car: usize) -> Option<u8> {
    let f = formation(code, route.cars)?;
    let from_zero = if (route.dir >= 0) == f.zero_leads_dir1 {
        car
    } else {
        route.cars - 1 - car
    };
    f.places.get(from_zero).copied()
}

/// Number painted on car `car` (0 = leading in travel order), if any.
pub fn car_number(code: &str, route: &Route, car: usize) -> Option<String> {
    let code = family(code);
    let base = representative(code, route);
    if base.is_empty() || car >= route.cars {
        return None;
    }
    if formation(code, route.cars).is_none() {
        // No evidence: the old behaviour, the same number on both cabs.
        let end = car == 0 || car + 1 == route.cars;
        return end.then(|| base.to_owned());
    }
    let p = set_place(code, route, car)?;
    let mut digits: Vec<char> = base.chars().collect();
    debug_assert!(digits.len() == 6, "{code} {base}");
    *digits.get_mut(3)? = char::from(b'0' + p);
    Some(digits.into_iter().collect())
}

/// Fleet number markings of one car, in the same body frame (and shell scale)
/// as its exterior mesh. `cab` marks either end car; the trailing one is the
/// same mesh turned round, so its nose badge is drawn here too.
pub fn plates(m: &mut Mesh, code: &str, cab: bool, number: &str, place: Option<u8>) {
    let code = family(code);
    let start = m.vertices.len();
    let doors = door_centres(code);
    let two = matches!(code, "K2" | "K2S" | "K2D");
    for s in SIDES {
        let p = Plane::new(v(s * 1.56, 0., 0.), -s * Vec3::Z, Vec3::Y);
        if two {
            if cab {
                let mark = -s * ((doors[0] + doors[1]) * 0.5);
                p.text(m, mark, 1.382, 0.011, 0.103, number, 0x2d3234);
            }
        } else if code.starts_with("K1") {
            super::korail_312::numbers(m, p, s, cab, number);
            if let Some(place) = place {
                super::korail_312::position(m, p, s, cab, place as usize);
            }
        } else if matches!(code, "Kc" | "Kf" | "Kh") {
            super::korail_regional::numbers(m, p, s, cab, number, code);
        } else if matches!(code, "Kd" | "Ki") {
            super::korail_bundang::numbers(m, p, s, cab, number, code);
        } else if code != "Ko" {
            for (k, &z) in doors.iter().enumerate() {
                if k % 2 == 0 {
                    p.text(m, -s * z + 0.881, 1.379, 0.012, 0.063, number, 0x38434a);
                }
            }
        }
    }
    if cab {
        if let Some((badge, h, ink)) = nose_badge(code) {
            badge.text(m, 0., 0., 0., h, number, ink);
        }
    }
    let scale = shell_scale(code);
    if scale != Vec3::ONE {
        m.scale_from(start, scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(key: &str, dir: i32) -> Vec<Option<String>> {
        let routes = Route::catalog();
        let r = routes
            .iter()
            .find(|r| r.code == key && r.dir == dir)
            .unwrap_or_else(|| panic!("{key} {dir}"));
        (0..r.cars).map(|car| car_number(&r.code, r, car)).collect()
    }
    fn all(v: &[&str]) -> Vec<Option<String>> {
        v.iter()
            .map(|s| (!s.is_empty()).then(|| s.to_string()))
            .collect()
    }

    #[test]
    fn ten_car_312_numbers_every_car_once() {
        let forward: Vec<_> = (0..10).map(|p| format!("312{p}25")).map(Some).collect();
        assert_eq!(numbers("K1", 1), forward);
        let mut back = forward.clone();
        back.reverse();
        assert_eq!(numbers("K1", -1), back);
        assert_eq!(numbers("K1S", 1), forward);
        assert_eq!(numbers("K1D", 1), forward);
        // Soyosan-bound (direction -1): 312025, car 1, trails.
        assert_eq!(numbers("K1", -1).last(), Some(&Some("312025".into())));
    }

    #[test]
    fn shuttle_invents_no_car_numbers() {
        // Game-only short set: the representative cab number on both ends,
        // never 312925 or a middle-car number on the fourth car.
        for dir in [1, -1] {
            assert_eq!(numbers("K1G", dir), all(&["312025", "", "", "312025"]));
        }
        let routes = Route::catalog();
        let r = routes.iter().find(|r| r.code == "K1G").unwrap();
        assert!((0..r.cars).all(|car| place(&r.code, r, car).is_none()));
    }

    #[test]
    fn regional_sets_follow_their_zero_end() {
        // 0 at Munsan: direction 1 leaves Munsan with car 9 in front.
        let kc = all(&[
            "321917", "321617", "321517", "321417", "321317", "321217", "321117", "321017",
        ]);
        assert_eq!(numbers("Kc", 1), kc);
        assert_eq!(numbers("KcS", 1), kc);
        assert_eq!(
            numbers("Kd", 1),
            all(&["351017", "351117", "351217", "351317", "351417", "351917"])
        );
        // Car labels (호차) count from the zero end.
        let labels = |key: &str| {
            numbers(key, 1)
                .iter()
                .map(|n| {
                    let n = n.as_deref().unwrap();
                    super::super::korail_bundang::car_label(key, n.as_bytes()[3] - b'0')
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(labels("Kd"), [1, 2, 3, 4, 5, 6].map(Some));
        assert_eq!(labels("Ki"), [1, 2, 3, 4].map(Some));
        assert_eq!(
            numbers("Ki", -1),
            all(&["391917", "391217", "391117", "391017"])
        );
        // Yeoju-bound (direction 1): 371912 trails.
        assert_eq!(
            numbers("Kh", 1),
            all(&["371012", "371112", "371212", "371912"])
        );
        // 0 at Cheongnyangni: Chuncheon-bound led by 361904, the other way
        // led by 361004.
        let kf = all(&[
            "361904", "361604", "361504", "361404", "361304", "361204", "361104", "361004",
        ]);
        assert_eq!(numbers("Kf", 1), kf);
        assert_eq!(numbers("KfG", 1), kf);
        assert_eq!(numbers("Kf", -1)[0].as_deref(), Some("361004"));
    }

    #[test]
    fn unsourced_stock_keeps_the_representative_number_on_both_cabs() {
        let k4 = numbers("K4", 1);
        assert_eq!(k4.first(), Some(&Some("4058".into())));
        assert_eq!(k4.last(), Some(&Some("4058".into())));
        assert!(k4[1..k4.len() - 1].iter().all(Option::is_none));
        assert_eq!(numbers("Ke", -1)[0].as_deref(), Some("2123"));
    }
}
