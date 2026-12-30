//! ITX-마음 출입문 옆의 두 줄. 상단의 호차와 판 밖의 좌석표는 maeum.rs에 남긴다.
use super::*;

/// 2026-11-03 일반열차 시각표 경부선 N9·Z67, 전라선 M54에서 대조한 세 운행.
/// 영문 역명은 한국철도공사 여객사업 소개의 표기를 따른다.
/// https://info.korail.com/infoeng/contents.do?key=1226
pub(super) fn words((number, end): (&str, Option<&str>)) -> Option<Words> {
    let (station, english) = match number {
        "1007" => ("부산", "Busan"),
        "1014" => ("서울역", "Seoul"),
        "1506" => ("용산", "Yongsan"),
        _ => return None,
    };
    let goal = if end == Some(station) { english } else { "" };
    Some(Words { number: number.into(), goal: goal.into() })
}

/// 실차의 1104 Seoul, 1503 Yeosu, 1163 Mokpo에서 보이는 황색 열번과 적색 영문.
/// 전환 주기는 알 수 없어 확인한 영문 화면을 유지한다.
pub(super) fn written(words: &Words) -> Material {
    let paint = |lit| {
        Arc::new(canvas_map(132., 67., |c, w, h| {
            c.set_fill_style(hex(if lit { 0 } else { 0x141719 }));
            c.fill_rect(0., 0., w, h);
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            let line = |s: &str, y, size, tint| {
                c.set_fill_style(hex(tint));
                c.set_font(Font::new(LETTERS, 600, size));
                c.fill_text(s, w / 2., y, Some(w - 12.));
            };
            line(&words.number, 15., 29., 0xffea69);
            if !words.goal.is_empty() {
                line(&words.goal, 45., 27., 0xff413b);
            }
            // 위 호차 칸의 4 px 간격을 잇는다.
            c.set_fill_style(hex(if lit { 0 } else { 0x080b0e }));
            for j in 0..30 {
                c.fill_rect(6. + 4. * j as f64, 0., 0.61, 60.);
            }
            for j in 0..15 {
                c.fill_rect(6., 4. * j as f64, 120., 0.61);
            }
        }))
    };
    Material { side: Side::Double, roughness: 0.54, ..plate(paint(false), paint(true), 1.4) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::intercity_schedule::ROWS;
    use crate::texture::Image;

    #[test]
    fn only_checked_services_light_their_destinations() {
        for (number, goal) in [("1007", "Busan"), ("1014", "Seoul"), ("1506", "Yongsan")] {
            let mut rows = ROWS.iter().filter(|r| r.number == number && r.type_ == "ITX-마음");
            let row = rows.next().unwrap();
            assert!(rows.next().is_none());
            let shown = words((row.number, row.terminus())).unwrap();
            assert_eq!([shown.number.as_str(), shown.goal.as_str()], [number, goal]);
            let dark = words((number, None)).unwrap();
            assert_eq!(dark.number, number);
            assert!(dark.goal.is_empty());
            assert_eq!(words((number, Some("조치원"))), Some(dark));
        }
        for n in ["", "107", "01007", "1007 ", "1001", "1104"] {
            assert!(words((n, Some("부산"))).is_none());
        }
        assert!(words(("1014", Some("부산"))).unwrap().goal.is_empty());
    }

    #[test]
    fn a_missing_destination_keeps_the_number_and_darkens_only_the_bottom() {
        let pixels = |end| {
            let sign = written(&words(("1506", end)).unwrap());
            let light = sign.emissive_map.unwrap();
            let Image::Canvas(c) = &light.image else { panic!() };
            assert_eq!([c.width, c.height], [132, 67]);
            let Image::Canvas(base) = &sign.map.as_ref().unwrap().image else { panic!() };
            let bytes = (c.width * c.height + base.width * base.height) * 4;
            assert!(bytes * 4 / 3 < 500_000);
            c.pixels().unwrap()
        };
        let (on, off) = (pixels(Some("용산")), pixels(None));
        let split = 132 * 4 * 30;
        assert!(on[..split] == off[..split]);
        let lit = |band: &[u8]| band.chunks_exact(4).any(|px| px[..3].iter().any(|&v| v > 100));
        assert!(lit(&on[..split]) && lit(&on[split..]) && !lit(&off[split..]));
    }

    #[test]
    fn four_cars_share_one_near_board_per_service_on_both_sides() {
        let kit = Surfaces::default();
        let kind = IntercityKind::Maeum;
        let set = make_detail(&kit, kind).unwrap();
        assert_eq!(set.cars.len(), 4);
        let [mut one, mut two] = [set.model.clone(), set.model.clone()];
        assert!(Live::for_service(&kit, "1", &mut one, kind, None).is_none());
        let a = Live::for_service(&kit, "1", &mut one, kind, Some(("1007", Some("부산")))).unwrap();
        let b = Live::for_service(&kit, "2", &mut two, kind, Some(("1014", Some("서울역")))).unwrap();
        assert_ne!(a.key, b.key);
        assert_eq!(a.words.goal, "Busan");
        assert_eq!(b.words.goal, "Seoul");
        for car in &set.cars {
            let count = |list: &[usize]| list.iter().filter(|&&i| set.model.draws[i].material == MAEUM).count();
            assert_eq!((count(&car.near), count(&car.middle)), (1, 0));
        }
        for ((plain, first), second) in set.model.draws.iter().zip(&one.draws).zip(&two.draws) {
            if plain.material == MAEUM {
                assert_eq!([first.material, second.material], [a.key, b.key]);
                let (Shape::Coach(g), Shape::Coach(x), Shape::Coach(y)) = (&plain.shape, &first.shape, &second.shape) else { panic!() };
                assert!(Arc::ptr_eq(g, x) && Arc::ptr_eq(g, y));
                assert_eq!((g.vertices.len(), g.indices.len()), (8, 12));
                assert!(g.vertices[0].position[0] * g.vertices[4].position[0] < 0.);
            } else {
                assert_eq!([first.material, second.material], [plain.material; 2]);
            }
        }
        let keys = [a.key, b.key];
        a.remove(&kit);
        assert!(!kit.has(keys[0]) && kit.has(keys[1]));
        b.remove(&kit);
        assert!(!kit.has(keys[1]) && kit.has(MAEUM));
    }
}
