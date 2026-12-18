//! Platforms and the choice of station-specific modules.
use super::*;

pub(super) fn platform_side(centre: Frame, stop: &Stop) -> f32 {
    if centre.gap < 2. || (stop.side == centre.side && centre.gap >= 6.) {
        stop.side
    } else {
        -centre.side
    }
}

// One five-metre bay per boarding face (half the deck for islands).
type PlatformBay = fn(&mut Mesh, Frame, Frame, f32, f32, f32, f32, f32, bool);

pub(super) fn platform_bay(route: &str, stop: &str) -> Option<PlatformBay> {
    Some(match (route, stop) {
        ("K1" | "K1S" | "K1D", "127") => k1_dongmyo::bay,
        ("K1" | "K1S" | "K1D", "128") => k1_dongdaemun::bay,
        ("K1" | "K1S" | "K1D", "130") => k1_jongno3::bay,
        ("K1" | "K1S" | "K1D", "131") => k1_jonggak::bay,
        ("K2", "210") => k2_ttukseom::bay,
        ("K2", "212") => k2_konkuk::bay,
        ("K2", "213") => k2_guui::bay,
        ("K2", "214") => k2_gangbyeon::bay,
        ("K2", "215") => k2_jamsillaru::bay,
        ("K2", "231") => k2_sindaebang_guro::bay::<false>,
        ("K2", "232") => k2_sindaebang_guro::bay::<true>,
        ("K2", "233") => k2_west_canopy::bay::<false>,
        ("K2", "237") => k2_west_canopy::bay::<true>,
        ("K2S", "211-1") => k2_yongdap::bay,
        ("K3", "327") => k3_gyeongbokgung::bay,
        ("K3", "328") => k3_anguk::bay,
        ("K3", "331") => k3_chungmuro::bay,
        ("K3", "350") => k3_garak::bay,
        ("Ke", "A11") => airport_t2::bay,
        ("Kb", "I201" | "I202") => incheon_skylight::bay,
        _ => return None,
    })
}

// Extra Line 1/2 dressing for one five-metre bay of one boarding face. Drawn
// after the shared fittings and any dedicated hall above; skips outer faces.
type K12Bay = fn(&mut Mesh, &Route, &Stop, Frame, Frame, f32, f32, f32, f32, f32, bool, i32, bool);

fn k12_bay(route: &str, stop: &str) -> Option<K12Bay> {
    // "100-3" -> (100, 3); "P157-1" -> south (157, 1).
    let (south, body) = match stop.strip_prefix('P') {
        Some(rest) => (true, rest),
        None => (false, stop),
    };
    let mut parts = body.splitn(2, '-');
    let n: i32 = parts.next()?.parse().ok()?;
    let sub: i32 = match parts.next() {
        Some(s) => s.parse().ok()?,
        None => 0,
    };
    Some(match route {
        "K1" | "K1S" | "K1D" | "K1G" if south => match n {
            142..=150 if sub == 0 || (n == 144 && sub == 1) => k12_anyang::bay,
            151..=164 if sub == 0 || (n == 157 && sub == 1) => k12_suwon::bay,
            165..=177 if sub == 0 => k12_cheonan::bay,
            _ => return None,
        },
        "K1" | "K1S" | "K1D" | "K1G" => match n {
            // 100-3, 100-2, 100-1 and 100 share the north group.
            100 if sub <= 3 => k12_north::bay,
            101..=109 if sub == 0 => k12_north::bay,
            110..=123 if sub == 0 => k12_dobong::bay,
            124..=133 if sub == 0 => k12_central::bay,
            134..=141 if sub == 0 => k12_yongsan::bay,
            142..=151 if sub == 0 => k12_bucheon::bay,
            152..=161 if sub == 0 => k12_incheon::bay,
            _ => return None,
        },
        // Both branches, junction stops included; K2's own 234 stays Hongdae.
        "K2S" if !south && n == 211 && sub <= 4 => k12_branch::bay,
        "K2D" if !south && n == 234 && sub <= 4 => k12_branch::bay,
        "K2" if sub == 0 => match n {
            201..=208 => k12_eulji::bay,
            216..=223 => k12_gangnam::bay,
            224..=230 => k12_sadang::bay,
            234..=236 | 238..=243 => k12_hongdae::bay,
            _ => return None,
        },
        _ => return None,
    })
}

// Boarding faces the K12 dressing may touch. At Seongsu the K2S export
// runs on the outer pair, so faces 2 and 3 belong to the K2 main line. The
// K2D export stops at Sindorim on one road in both directions (face 0,
// Kkachisan-bound, Q43298_Sindorim_A04.JPG); the far face is unverified.
fn k12_face(route: &str, stop: &str, k: i32) -> bool {
    match (route, stop) {
        ("K2S", "211") => k < 2,
        ("K2D", "234") => k == 0,
        _ => true,
    }
}

// Height of an opaque K12 soffit spanning the face from at most 0.27 m off
// the edge, for stations whose module draws it unconditionally. Only these
// certainly bury the common aisle light (it hangs 0.33 m below the roof).
fn k12_soffit(route: &str, stop: &str, roof: f32) -> Option<f32> {
    match (route, stop) {
        // k12_eulji: `level(x(0.26), x(deck), roof - 1.26)` for 201..208.
        ("K2", "201" | "202" | "203" | "204" | "205" | "206" | "207" | "208") => Some(roof - 1.26),
        // k12_sadang: `level(x(0.27), x(deck), roof.min(5.52))` for 224..230.
        ("K2", "224" | "225" | "226" | "227" | "228" | "229" | "230") => Some(roof.min(5.52)),
        // k12_branch::soffit at roof - 0.59.
        ("K2S", "211-3" | "211-4") | ("K2D", "234" | "234-4") => Some(roof - 0.59),
        _ => None,
    }
}

// True when the renderer must also draw a separate set of sliding leaves.
pub(super) fn station(m: &mut Mesh, route: &Route, stop: &Stop) -> bool {
    let screens = platform_doors::installed(route, stop);
    if screens {
        stop_target::build(m, route, stop);
    }
    // Guil is two-level; its roads, decks and platforms are one unit.
    if guro_junction::guil_station(m, route, stop) {
        return screens && stop.serve;
    }
    if light_rail_halls::station(m, route, stop) {
        // The depot has open gaps in a low rail, not sliding glass doors.
        return route.code == "Km" && stop.serve;
    }
    if suseo::station(m, route, stop) {
        return stop.serve;
    }
    if route.code == "Ka" && stop.code == "I110" {
        gyeyang::station(m, route, stop);
        return stop.serve;
    }
    if route.code == "Ke" && stop.code == "A10" {
        airport_t1::station(m, route, stop);
        return stop.serve;
    }
    gangnam_dx::station(m, route, stop);
    k4_changdong::crossing(m, route, stop);
    let changdong = k4_changdong::upper(route, stop);
    let changdong_islands = k4_changdong::islands(route, stop);
    let centre = seongsu::outer(route, stop.d);
    let exterior = k1_exterior::layout(&route.code, &stop.code);
    let yard = k1_sindorim_guro::faces(route, stop);
    let gyeongin = k1_gyeongin::Twin::at(route, stop);
    let detail = platform_bay(&route.code, &stop.code);
    let detailed_stop = detail.map(|_| stop.code.as_str());
    let terminal_two = detailed_stop == Some("A11");
    let skylight = matches!(detailed_stop, Some("I201" | "I202"));
    let konkuk = detailed_stop == Some("212");
    let wall_posts = matches!(detailed_stop, Some("231" | "232" | "233" | "237"));
    let line1_ceiling = detail.is_some() && matches!(route.code.as_str(), "K1" | "K1S" | "K1D");
    let dongdaemun = detailed_stop == Some("128");
    let line2_canopy = detail.is_some() && matches!(route.code.as_str(), "K2" | "K2S");
    let gyeongbokgung = detailed_stop == Some("327");
    let chungmuro = detailed_stop == Some("331");
    let garak = detailed_stop == Some("350");
    let oksu = route.code == "K3" && stop.code == "335";
    let seongsu = seongsu::matches(route, stop);
    let arched = oksu || seongsu;
    let sari = route.code == "Kd" && stop.code == "K250";
    let gojan = route.code == "Kd" && stop.code == "K253";
    let bubal = bubal::matches(route, stop);
    let maglev_hall = route.code == "Kp" && stop.code == "101";
    let daylight = k4_daylight::Roof::at(&route.code, &stop.code);
    let wondang = k3_wondang::matches(route, stop);
    let local_canopy = sari || gojan || bubal || maglev_hall || daylight.is_some() || wondang;
    let bokjeong = route.code == "K8" && stop.code == "820";
    let line5 = matches!(route.code.as_str(), "K5" | "K5M");
    let banghwa = line5 && stop.code == "510";
    let yeouinaru = line5 && stop.code == "527";
    let gwanghwamun = line5 && stop.code == "533";
    let line6_stop = (route.code == "K6").then_some(stop.code.as_str());
    let jangam = route.code == "K7" && stop.code == "709";
    let shed = enclosed_shed::Shed::at(&route.code, &stop.code);
    let kj = kj_skylight::Hall::at(&route.code, &stop.code);
    let gasan = route.code == "K7" && stop.code == "746";
    let seoknam = route.code == "K7" && stop.code == "761";
    let sinjeong = k2_sinjeong::Hall::at(&route.code, &stop.code);
    let open_aisle = gasan || dongdaemun || k8_aisle::matches(route, stop);
    let square_lights = k8_lights::matches(route, stop);
    let songpa = k9_songpa::Hall::at(route, stop);
    let door_pads =
        songpa.is_some() || route.code == "K8" && matches!(stop.code.as_str(), "807" | "808");
    let seonyudo = matches!(route.code.as_str(), "K9" | "K9X") && stop.code == "912";
    let dongjak = route.code == "K4" && stop.code == "431";
    let north = k4_north::Hall::at(&route.code, &stop.code);
    let jayang = route.code == "K7" && stop.code == "728";
    let custom_fittings = arched
        || north.is_some()
        || jayang
        || !yard.is_empty()
        || sinjeong.is_some()
        || seonyudo
        || dongjak
        || changdong
        || gasan
        || line1_ceiling
        || line2_canopy
        || kj.is_some()
        || exterior.is_some()
        || terminal_two
        || skylight;
    let custom_lights = custom_fittings || garak || local_canopy;
    // Yeokgok (146): k12_bucheon draws one central post row per island.
    let yeokgok = gyeongin.is_some() && stop.code == "146";
    let custom_supports = custom_fittings || local_canopy || open_aisle || gyeongbokgung || yeokgok;
    let campus = route.code == "K2" && stop.code == "209";
    if campus {
        hanyang::station(m, route, stop);
    }
    let underground = centre.tunnel;
    let start = ((stop.d - stop.length * 0.5) / 5.).round() as i32;
    let end = ((stop.d + stop.length * 0.5) / 5.).round() as i32;
    let single = centre.gap < 2.;
    let island = stop.side == centre.side && centre.gap >= 6.;
    let direction = if island || seongsu {
        centre.side
    } else if single {
        stop.side
    } else {
        -centre.side
    };
    let wall = if jayang {
        0x8bcbb6
    } else if underground {
        0xc0bdb2
    } else {
        0xbfc5c2
    };
    let trim = if jayang { 0x327c83 } else { route.color };
    let floor = if route.car_length < 17. { 1.03 } else { 1.13 };
    if maglev_hall {
        maglev_t1::hall(m, route, stop, start..end, floor);
    }
    // Seongsu and Bubal have two islands. Each pair of half-decks meets
    // at the post line; only the first pair of faces owns the canopies.
    let ends = if !yard.is_empty() {
        yard.len() as i32
    } else if seongsu || bubal || gyeongin.is_some() {
        4
    } else if single {
        1
    } else {
        2
    };
    let face = |f: Frame, k: i32| {
        if let Some(face) = yard.get(k as usize) {
            return (face.edge, face.side);
        }
        if bubal {
            return bubal::face(f, k);
        }
        if let Some(twin) = gyeongin {
            return twin.face(f, k);
        }
        let side = if k == 0 || k == 3 {
            direction
        } else {
            -direction
        };
        (track_axis(f, k) + side * 1.61, side)
    };
    let roof = if campus {
        6.57
    } else if shed.is_some() {
        enclosed_shed::BEARING
    } else if konkuk {
        // Track-spanning trusses clear the top of the 6.60 m overhead
        // crossbar (6.695 m), including the depth of their lower chords.
        7.3
    } else if detailed_stop == Some("214") {
        7.0
    } else if underground || jayang {
        6.89
    } else {
        OUTDOOR_ROOF
    };
    let k12 = k12_bay(&route.code, &stop.code);
    // Ganeung (109), Mangwolsa (112), HUFS (122): k12 modules draw the
    // outer wall above the deck; keep only the plain plinth beneath it.
    let open_wall = k12_north::replaces_wall(&route.code, &stop.code)
        || k12_dobong::replaces_wall(&route.code, &stop.code);
    for i in start..end {
        let d = i as f32 * 5.;
        let a = seongsu::outer(route, d);
        let b = seongsu::outer(route, d + 5.);
        let bay = i - start;
        if changdong {
            k4_changdong::bay(m, a, b, i == start, i + 1 == end);
        }
        let post = bay % 2 == 0 && !(oksu && (d - stop.d).abs() < 8.);
        let shared_roof = underground
            || jayang
            || (island
                && exterior.is_none()
                && !changdong_islands
                && yard.is_empty()
                && gyeongin.is_none()
                && !k12_north::replaces_roof(&route.code, &stop.code));
        // k1_exterior (Gaebong, Dongincheon) owns those two island roofs.
        if let Some(twin) = gyeongin.filter(|_| exterior.is_none()) {
            twin.roof(m, a, b, roof, post);
        }
        if !arched && !sari && !dongjak && !chungmuro && daylight.is_none() && shared_roof {
            let w = width(a)
                + if jayang {
                    2.51
                } else if island {
                    0.75
                } else {
                    5.94
                };
            let mid = offset(a) * 0.5;
            level(
                m,
                a,
                b,
                mid - w,
                mid + w,
                roof,
                if jayang { 0x507d80 } else { 0x77766f },
            );
            if post {
                block(m, a, [mid, roof - 0.24, 0.], [2. * w, 0.49, 0.48], 0x868482)
            }
            if underground && island {
                for s in [-1., 1.] {
                    let x = mid + s * w;
                    strip(m, a, b, x, x, -0.66, -0.66, 0., roof + 0.66, wall);
                    strip(
                        m,
                        a,
                        b,
                        x - s * 0.05,
                        x - s * 0.05,
                        2.52,
                        2.52,
                        0.,
                        0.46,
                        trim,
                    );
                }
            }
        }
        for k in 0..ends {
            let (edge, s) = face(a, k);
            let apron = yard.get(k as usize);
            let deck = if let Some(face) = apron {
                face.deck
            } else if bubal {
                bubal::HALF_DECK
            } else if let Some(twin) = gyeongin {
                twin.deck()
            } else if seongsu {
                seongsu::split(a) * 0.5 - 1.61
            } else if changdong_islands {
                k4_changdong::DECK
            } else if island {
                (a.gap * 0.5 - 1.61).max(1.18)
            } else if jayang {
                7.71
            } else {
                6.01
            };
            let outside = edge + s * deck;
            let outer = campus && s == -(route.dir as f32);
            let column = edge
                + s * if seongsu || bubal || yeokgok {
                    deck
                } else if let Some(profile) = daylight {
                    profile.post_inset(a)
                } else if island {
                    deck * 0.72
                } else if wall_posts {
                    // Set the shared benches against the window parapet.
                    deck - 0.88
                } else {
                    3.37
                };
            if let Some(hall) = sinjeong {
                hall.bay(m, stop, a, b, edge, s, deck, floor, bay);
            } else if let Some(draw) = detail {
                draw(m, a, b, edge, s, deck, floor, roof, post);
            } else if let Some(profile) = daylight {
                profile.bay(m, a, b, edge, s, floor, post, i + 1 == end);
            } else if bubal && k < 2 {
                bubal::canopy(m, a, b, column, floor, post, i + 1 == end);
            } else if gojan {
                gojan::bay(m, a, b, edge, s, floor, post, i + 1 == end);
            } else if wondang {
                k3_wondang::bay(m, a, b, edge, s, deck, floor, post, i + 1 == end);
            } else if seongsu && k < 2 {
                seongsu::canopy(m, a, b, edge, column, column + s * deck, floor, roof, post);
            } else if oksu {
                if k == 0 {
                    oksu_exterior::bay(m, a, b, outside, column, roof, i == start, i + 1 == end);
                }
                if i == start {
                    let (x, _) = face(centre, k);
                    oksu::parapet(m, centre, x, x + s * deck, floor);
                }
                oksu::canopy(m, a, b, edge, column, outside, floor, roof, post);
            } else if sari {
                sari::bay(
                    m,
                    a,
                    b,
                    [edge, column, outside],
                    floor,
                    roof,
                    post,
                    i + 1 == end,
                );
            } else if seonyudo {
                seonyudo::bay(m, a, b, edge, s, deck, column, floor, post);
            } else if dongjak {
                dongjak::bay(m, a, b, edge, s, post, i + 1 == end);
            } else if changdong_islands {
                k4_changdong::island(m, a, b, edge, s);
            }
            let bar = |m: &mut Mesh, t: f32, w: f32, y: f32, c: u32| {
                level(m, a, b, edge + s * t, edge + s * (t + w), y, c)
            };
            if !garak {
                bar(
                    m,
                    0.,
                    deck,
                    floor,
                    GRANITE | if jayang { 0xfffcf4 } else { 0xeee9dc },
                );
            }
            bar(m, 0., 0.23, floor + 0.013, 0x636668);
            if !campus && !door_pads {
                // On a narrow island the boxed posts at deck * 0.72 (0.58 m
                // with a k12 finish) reach over tactile::bay's guide line at
                // 2.01..2.32 m: Dongam, p1/057-154. Move the line itself to
                // 0.1 m inside the post where it still clears the warning
                // tiles by 0.6 m; elsewhere the shared layout is unchanged.
                let boxed = island
                    && !custom_supports
                    && songpa.is_none()
                    && !(bokjeong
                        || banghwa
                        || gwanghwamun
                        || yeouinaru
                        || line6_stop == Some("631"));
                let post_face = (column - edge) * s - 0.29;
                let guide = post_face - 0.1 - 0.31;
                if boxed && deck > 2.42 && post_face < 2.32 && guide > 0.84 + 0.6 {
                    // deck 2.42 keeps the warning tiles and drops the ribs.
                    tactile::bay(m, a, b, edge, s, floor, 2.42);
                    bar(m, guide, 0.31, floor + 0.017, 0xd59e38);
                    for rib in [0.047, 0.137, 0.227] {
                        bar(m, guide + rib, 0.036, floor + 0.022, 0xffcd61);
                    }
                } else {
                    tactile::bay(m, a, b, edge, s, floor, deck);
                }
            } else if campus && !outer {
                bar(m, 0.53, 0.31, floor + 0.019, 0xdca33d);
                if deck > 2.42 {
                    bar(m, 2.01, 0.31, floor + 0.017, 0xe3b84d)
                }
            }
            strip(
                m,
                a,
                b,
                edge,
                edge,
                -0.46,
                -0.46,
                0.,
                floor + 0.46,
                0x908980,
            );
            strip(
                m,
                a,
                b,
                edge - s * 0.037,
                edge - s * 0.037,
                floor - 0.21,
                floor - 0.21,
                0.,
                0.21,
                0xd4cfc2,
            );
            if apron.is_none() && !island && !campus && !local_canopy && !changdong {
                strip(
                    m,
                    a,
                    b,
                    outside,
                    outside,
                    -1.47,
                    -1.47,
                    0.,
                    floor + if seoknam || open_wall { 1.47 } else { 2.47 },
                    wall,
                );
                bar(m, 0., deck, -1.45, 0x76736e);
                if seoknam {
                    k7_seoknam::bay(m, a, b, edge, s, deck, floor, roof, post);
                } else if let Some(k1_exterior::Layout::Gwangmyeong) = exterior {
                    k1_exterior::wall(m, a, b, outside, s, floor, roof);
                } else if underground {
                    strip(
                        m,
                        a,
                        b,
                        outside,
                        outside,
                        floor + 1.,
                        floor + 1.,
                        0.,
                        roof - floor - 1.,
                        TILE | wall,
                    );
                    if !dongdaemun && sinjeong.is_none() {
                        strip(
                            m,
                            a,
                            b,
                            outside - s * 0.054,
                            outside - s * 0.054,
                            2.64,
                            2.64,
                            0.,
                            0.42,
                            route.color,
                        );
                    }
                } else if let Some(hall) = north {
                    hall.bay(m, a, b, outside, s, i + 1 == end);
                } else if let Some(shed) = shed {
                    shed.bay(m, a, b, outside, s, i + 1 == end);
                } else if jayang {
                    jayang::bay(
                        m,
                        a,
                        b,
                        [edge, column, outside],
                        [floor, roof],
                        post,
                        [i == start, i + 1 == end],
                    );
                } else if let Some(hall) = kj {
                    hall.bay(m, a, b, edge, s, deck, floor, post, i + 1 == end);
                } else if !line2_canopy && !skylight {
                    let screen = if arched {
                        crate::mesh::GLASS | 0xabbaaf
                    } else {
                        0x698792
                    };
                    if !open_wall {
                        strip(m, a, b, outside, outside, 2.09, 2.09, 0., 1.75, screen);
                        block(m, a, [outside, 3.06, 0.], [0.12, 2.12, 0.105], trim);
                    }
                    if jangam {
                        k7_jangam::bay(m, a, b, edge, s, deck, roof, i + 1 == end);
                    } else if !arched && !dongjak {
                        bar(m, -0.4, deck + 0.7, roof, 0x8b9493);
                        strip(
                            m,
                            a,
                            b,
                            edge - s * 0.41,
                            edge - s * 0.41,
                            roof - 0.32,
                            roof - 0.32,
                            0.,
                            0.38,
                            0x597581,
                        );
                    }
                }
            }
            if outer {
                continue;
            }
            if k == 0 {
                korail_led::platform_bay(m, route, stop, a, edge, s, deck, floor, roof, bay);
            }
            let mut buried_light = false;
            if let Some(dress) = k12.filter(|_| k12_face(&route.code, &stop.code, k)) {
                dress(
                    m, route, stop, a, b, edge, s, deck, floor, roof, post, bay, island,
                );
                // The light spans 1.665..1.855 m and hangs to roof - 0.389.
                buried_light = deck > 1.86
                    && k12_soffit(&route.code, &stop.code, roof).is_some_and(|y| y < roof - 0.40);
            }
            if let Some(face) = apron {
                face.bay(m, route, stop, a, b, floor, bay);
            } else if let Some(layout) = exterior {
                // One gable per whole island, from its local boarding face.
                match gyeongin {
                    Some(twin) if k < 2 => {
                        layout.bay(m, route, stop, a, b, edge, s, 2. * twin.deck(), floor, bay)
                    }
                    Some(_) => {}
                    None => layout.bay(m, route, stop, a, b, edge, s, deck, floor, bay),
                }
            } else if gasan {
                k7_gasan::bay(m, a, b, edge, s, deck, floor, roof, post);
                // Mount below the vault, clear of the stripe 54 mm off the wall.
                if bay % 8 == 4 {
                    nameplate(m, route, stop, a, outside - s * 0.12, s, false);
                }
            } else if maglev_hall {
                if bay % 8 == 4 {
                    nameplate(m, route, stop, a, outside - s * 0.12, s, false);
                }
            } else if bay % 8 == 3 && deck > 2.42 && !(bubal && k >= 2) {
                let x = edge + s * 1.89;
                if songpa.is_some() {
                    k9_songpa::sign(m, route, stop, a, x);
                } else if dongjak {
                    dongjak::display(m, a, x);
                } else if line2_canopy {
                    // Inset from the boarding edge, not world X: the opposite
                    // platform mirrors both the roof pitch and the hangers.
                    let (y, rods) = canopy_sign(&stop.code, deck, roof, a.gap);
                    let hangers = rods.map(|(inset, height)| (edge + s * inset, height));
                    suspended_sign(m, route, stop, a, x, y, 1.64, hangers, false);
                } else if local_canopy {
                    // Hang the board from two points on the sloped roof,
                    // rather than running equal-length rods through the skin.
                    let (y, mounts) = if let Some(profile) = daylight {
                        profile.sign()
                    } else if wondang {
                        (4.56, k3_wondang::mounts(deck, a.gap))
                    } else if gojan {
                        (4.98, [7.29, 6.95])
                    } else if sari {
                        (4.47, [6.34, 5.82])
                    } else {
                        (4.51, [6.36, 6.15])
                    };
                    let hangers = [(x - s * 1.04, mounts[0]), (x + s * 1.04, mounts[1])];
                    suspended_sign(m, route, stop, a, x, y, 1.64, hangers, false);
                } else {
                    let y = if seonyudo { floor + 2.98 } else { 4.98 };
                    hanging_sign(m, route, stop, a, x, y, jayang);
                }
            }
            if line6_stop == Some("610") {
                k6_eungam::bay(m, a, b, edge, s, deck, roof);
            } else if line6_stop == Some("648") {
                k6_sinnae::bay(m, a, b, edge, s, deck, roof);
            } else if matches!(line6_stop, Some("613" | "631" | "640")) {
                k6_vault::bay(m, a, b, edge, s, deck, roof);
                k6_lights::bay(m, a, b, edge, s, roof, &stop.code);
            } else if let Some(hall) = songpa {
                let index = if route.dir > 0 { bay } else { end - i - 1 };
                hall.bay(m, route, stop, a, b, edge, s, deck, floor, index, k);
            } else if square_lights {
                k8_lights::bay(m, a, edge, s, deck, roof);
            } else if !custom_lights && !buried_light {
                let light = edge + s * 1.76;
                let drop = if gyeongbokgung { 1. } else { 0.33 };
                block(
                    m,
                    a,
                    [light, roof - drop, 2.51],
                    [0.19, 0.117, 4.62],
                    LIT | 0xeaf8e9,
                );
            }
            let signed = bay % 8 == 4;
            if post && !custom_supports && songpa.is_none() {
                if bokjeong {
                    bokjeong::column(m, a, column, floor, roof, signed);
                } else if banghwa {
                    k5_banghwa::column(m, a, column, floor, roof);
                } else if gwanghwamun {
                    k5_gwanghwamun::column(m, a, column, floor, roof);
                } else if line6_stop == Some("631") {
                    k6_hangangjin::column(m, a, column, floor, roof);
                } else if yeouinaru {
                    yeouinaru::pillar(m, a, column, floor, roof, deck, bay);
                } else {
                    block(
                        m,
                        a,
                        [column, (floor + roof) * 0.5, 0.],
                        [0.51, roof - floor, 0.57],
                        wall,
                    );
                    block(m, a, [column, 1.47, 0.], [0.54, 0.68, 0.61], 0x6f7c80);
                    block(m, a, [column, 3.36, 0.], [0.56, 0.24, 0.61], trim);
                }
                if !chungmuro {
                    block(
                        m,
                        a,
                        [column - s * 0.86, roof - 0.33, 0.],
                        [4.79, 0.43, 0.41],
                        STEEL,
                    );
                }
            }
            if post
                && exterior.is_none()
                && !maglev_hall
                && songpa.is_none()
                && apron.is_none()
                && sinjeong.is_none()
            {
                if signed && kj.is_some() {
                    kj_skylight::post_sign(m, route, stop, a, outside, s);
                } else if signed && skylight {
                    nameplate(m, route, stop, a, outside - s * 0.12, s, false);
                } else if signed && !yeouinaru && !open_aisle {
                    let clearance = if detailed_stop == Some("127") {
                        0.63
                    } else if detailed_stop == Some("211-1") {
                        // Backing meets the 0.155 m half-width steel flanges.
                        0.21
                    } else if terminal_two {
                        airport_t2::RADIUS + 0.06
                    } else if gyeongbokgung {
                        0.50
                    } else if dongjak {
                        0.51
                    } else if banghwa {
                        0.55
                    } else if gwanghwamun {
                        0.52
                    } else if line6_stop == Some("631") {
                        k6_hangangjin::RADIUS + 0.06
                    } else if bokjeong {
                        bokjeong::RADIUS + 0.06
                    } else if let Some(profile) = daylight {
                        profile.radius() + 0.056
                    } else if gojan {
                        // The cranked post leans away from the boarding edge.
                        -0.11
                    } else if seonyudo {
                        0.82
                    } else {
                        0.31
                    };
                    // Seat the 112 mm backing against each wall post's inner face.
                    let backing = match detailed_stop {
                        Some("231" | "232") => outside - s * (0.28 + 0.26 + 0.056),
                        Some("233") => outside - s * (0.24 + 0.235 + 0.056),
                        Some("237") => outside - s * (0.24 + 0.23 + 0.056),
                        _ => column - s * clearance,
                    };
                    nameplate(
                        m,
                        route,
                        stop,
                        a,
                        backing,
                        s,
                        jayang || bokjeong || gyeongbokgung,
                    );
                }
                if bokjeong && bay % 8 == 2 {
                    bokjeong::bench(m, a, column, floor);
                } else if k < 2
                    && !bubal
                    && bay % 8 == 2
                    && deck > 3.
                    && !(oksu && (d + 2.14 - stop.d).abs() < 9.4)
                {
                    let x = column + s * 0.51;
                    let top = floor + 0.46;
                    block(m, a, [x, top - 0.075, 2.14], [0.55, 0.15, 2.8], 0x956b47);
                    block(
                        m,
                        a,
                        [x + s * 0.25, top + 0.205, 2.14],
                        [0.095, 0.54, 2.8],
                        0xa87348,
                    );
                    for t in [1.21, 3.04] {
                        block(m, a, [x, floor + 0.16, t], [0.37, 0.32, 0.076], STEEL)
                    }
                    if stop.serve && !island && !seongsu {
                        seated::bench(m, a, s, [x, top, 2.14], floor, 0.56);
                    }
                }
            }
            if campus {
                // Both faces, including the gates, belong to hanyang::station.
                continue;
            }
            let screens = screens && gyeongin.is_none_or(|t| t.screened(k));
            if gyeongin.is_some_and(|t| !t.screened(k)) {
                k1_gyeongin::fence(m, a, b, edge, s, floor, bay);
            }
            if screens && !konkuk && i == start {
                platform_doors::run(m, route, stop, k, s, floor, start..end, |f| face(f, k).0);
            }
            // Close the screen-door run at both ends, where the driver's
            // cab sits beyond the final passenger doorway. Include the
            // platform end wall, post, service gate and return railing.
            if i == start || i + 1 == end {
                let last = i + 1 == end;
                let frame = if last { b } else { a };
                let edge = if konkuk { edge } else { face(frame, k).0 };
                let panel = edge + s * 0.16;
                let dz = if last { -1. } else { 1. };
                let back = panel + s * (deck - 0.16) * 0.5;
                if konkuk {
                    k2_konkuk::end(m, frame, panel, back, deck, floor);
                    continue;
                }
                if screens {
                    block(m, frame, [panel, 2.49, 0.], [0.19, 2.84, 0.24], 0x929995);
                    block(
                        m,
                        frame,
                        [panel, 2.49, dz * platform_doors::GATE],
                        [0.145, 2.81, 0.091],
                        0x555b59,
                    );
                    block(
                        m,
                        frame,
                        [panel, 2.47, dz * 0.358],
                        [0.105, 1.96, 0.59],
                        0x698187,
                    );
                    block(
                        m,
                        frame,
                        [panel, 3.675, dz * 0.364],
                        [0.182, 0.365, 0.77],
                        0x566064,
                    );
                    block(
                        m,
                        frame,
                        [panel - s * 0.101, 3.67, dz * 0.367],
                        [0.018, 0.13, 0.26],
                        LIT | 0xffbc52,
                    );
                    block(
                        m,
                        frame,
                        [panel - s * 0.063, 2.35, dz * 0.37],
                        [0.036, 0.34, 0.39],
                        0xf6ede3,
                    );
                    block(
                        m,
                        frame,
                        [panel - s * 0.085, 2.45, dz * 0.37],
                        [0.018, 0.086, 0.39],
                        0xa62617,
                    );
                }
                let h = if underground { roof } else { floor };
                let low = if underground { 0. } else { -1.45 };
                block(
                    m,
                    frame,
                    [edge + s * deck * 0.5, (low + h) * 0.5, 0.],
                    [deck, h - low, 0.19],
                    wall,
                );
                if maglev_hall && last == (route.dir < 0) {
                    // The deck continues into the terminal through fare gates.
                    continue;
                }
                if !underground && !jayang {
                    if kj.is_some() {
                        kj_skylight::end_wall(m, frame, panel, outside, floor);
                        continue;
                    }
                    if skylight {
                        incheon_skylight::end_wall(m, frame, edge, s, deck, floor);
                    }
                    let n = (deck / 1.22).ceil() as i32;
                    for j in 0..=n {
                        let x = panel + s * (deck - 0.16) * j as f32 / n as f32;
                        block(m, frame, [x, floor + 0.68, 0.], [0.076, 1.41, 0.082], STEEL);
                    }
                    for h in [0.19, 0.72, 1.36] {
                        block(
                            m,
                            frame,
                            [back, floor + h, 0.],
                            [deck - 0.16, 0.073, 0.068],
                            STEEL,
                        );
                    }
                    if custom_supports {
                        continue;
                    }
                    block(
                        m,
                        frame,
                        [column, (floor + roof) * 0.5, 0.],
                        [0.48, roof - floor, 0.49],
                        wall,
                    );
                    block(
                        m,
                        frame,
                        [column - s * 0.83, roof - 0.19, 0.],
                        [4.99, 0.44, 0.34],
                        STEEL,
                    );
                }
            }
        }
    }
    if konkuk {
        platform_doors::special(m, route, stop);
    }
    if door_pads {
        for d in platform_doors::positions(route, stop) {
            let f = seongsu::outer(route, d);
            for k in 0..ends {
                let (edge, side) = face(f, k);
                k8_tactile::pad(m, f, edge, side, floor);
            }
        }
    }
    screens && stop.serve
}

pub(super) const OUTDOOR_ROOF: f32 = 6.42;

#[cfg(test)]
mod k12_tests {
    use super::*;

    fn id(f: Option<K12Bay>) -> Option<usize> {
        f.map(|f| f as usize)
    }

    #[test]
    fn line_one_and_two_codes_route_to_their_groups() {
        let north = Some(k12_north::bay as K12Bay as usize);
        let anyang = Some(k12_anyang::bay as K12Bay as usize);
        for code in ["100-3", "100-2", "100-1", "100", "101", "109"] {
            assert_eq!(id(k12_bay("K1", code)), north, "{code}");
        }
        assert_eq!(
            id(k12_bay("K1", "110")),
            Some(k12_dobong::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1D", "133")),
            Some(k12_central::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1", "142")),
            Some(k12_bucheon::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1", "161")),
            Some(k12_incheon::bay as K12Bay as usize)
        );
        for code in ["P142", "P144-1", "P150"] {
            assert_eq!(id(k12_bay("K1G", code)), anyang, "{code}");
        }
        assert_eq!(
            id(k12_bay("K2", "201")),
            Some(k12_eulji::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K2", "230")),
            Some(k12_sadang::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K2", "216")),
            Some(k12_gangnam::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1G", "139")),
            Some(k12_yongsan::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1D", "P157-1")),
            Some(k12_suwon::bay as K12Bay as usize)
        );
        let hongdae = Some(k12_hongdae::bay as K12Bay as usize);
        for code in ["234", "236", "238", "243"] {
            assert_eq!(id(k12_bay("K2", code)), hongdae, "{code}");
        }
        let branch = Some(k12_branch::bay as K12Bay as usize);
        for (route, code) in [
            ("K2S", "211"),
            ("K2S", "211-4"),
            ("K2D", "234"),
            ("K2D", "234-4"),
        ] {
            assert_eq!(id(k12_bay(route, code)), branch, "{route} {code}");
        }
        // Dedicated K2 halls keep their own bays only.
        for code in ["209", "210", "215", "231", "232", "233", "237"] {
            assert_eq!(k12_bay("K2", code).map(|_| ()), None, "{code}");
        }
        assert_eq!(
            id(k12_bay("K1S", "P165")),
            Some(k12_cheonan::bay as K12Bay as usize)
        );
        assert_eq!(
            id(k12_bay("K1S", "P177")),
            Some(k12_cheonan::bay as K12Bay as usize)
        );
        for code in ["P178", "P144-2", "P157-2", "100-4", "X1", ""] {
            assert_eq!(k12_bay("K1S", code).map(|_| ()), None, "{code}");
        }
        // Branch codes are strict: only each branch's own junction and stops.
        for (route, code) in [
            ("K2S", "211-5"),
            ("K2S", "234"),
            ("K2S", "P211"),
            ("K2S", "212"),
            ("K2D", "211"),
            ("K2D", "234-5"),
            ("K2D", "235"),
        ] {
            assert_eq!(k12_bay(route, code).map(|_| ()), None, "{route} {code}");
        }
    }

    // Written from the assignment ranges, independently of `k12_bay`.
    fn expected(route: &str, code: &str) -> Option<&'static str> {
        let range = |p: &'static str, lo: i32, hi: i32| (lo..=hi).map(move |n| format!("{p}{n}"));
        let groups: Vec<(&str, &[&str], Vec<String>)> = vec![
            ("north", &["K1", "K1S", "K1D", "K1G"], {
                let mut v: Vec<String> =
                    ["100-3", "100-2", "100-1", "100"].map(String::from).into();
                v.extend(range("", 101, 109));
                v
            }),
            (
                "dobong",
                &["K1", "K1S", "K1D", "K1G"],
                range("", 110, 123).collect(),
            ),
            (
                "central",
                &["K1", "K1S", "K1D", "K1G"],
                range("", 124, 133).collect(),
            ),
            (
                "yongsan",
                &["K1", "K1S", "K1D", "K1G"],
                range("", 134, 141).collect(),
            ),
            (
                "bucheon",
                &["K1", "K1S", "K1D", "K1G"],
                range("", 142, 151).collect(),
            ),
            (
                "incheon",
                &["K1", "K1S", "K1D", "K1G"],
                range("", 152, 161).collect(),
            ),
            ("anyang", &["K1", "K1S", "K1D", "K1G"], {
                let mut v: Vec<String> = range("P", 142, 150).collect();
                v.push("P144-1".into());
                v
            }),
            ("suwon", &["K1", "K1S", "K1D", "K1G"], {
                let mut v: Vec<String> = range("P", 151, 164).collect();
                v.push("P157-1".into());
                v
            }),
            (
                "cheonan",
                &["K1", "K1S", "K1D", "K1G"],
                range("P", 165, 177).collect(),
            ),
            ("eulji", &["K2"], range("", 201, 208).collect()),
            ("gangnam", &["K2"], range("", 216, 223).collect()),
            ("sadang", &["K2"], range("", 224, 230).collect()),
            (
                "hongdae",
                &["K2"],
                range("", 234, 236).chain(range("", 238, 243)).collect(),
            ),
            (
                "branch",
                &["K2S"],
                ["211", "211-1", "211-2", "211-3", "211-4"]
                    .map(String::from)
                    .into(),
            ),
            (
                "branch",
                &["K2D"],
                ["234", "234-1", "234-2", "234-3", "234-4"]
                    .map(String::from)
                    .into(),
            ),
        ];
        groups
            .into_iter()
            .find(|(_, routes, codes)| routes.contains(&route) && codes.iter().any(|c| c == code))
            .map(|(name, _, _)| name)
    }

    fn module(name: &str) -> usize {
        (match name {
            "north" => k12_north::bay as K12Bay,
            "dobong" => k12_dobong::bay,
            "central" => k12_central::bay,
            "yongsan" => k12_yongsan::bay,
            "bucheon" => k12_bucheon::bay,
            "incheon" => k12_incheon::bay,
            "anyang" => k12_anyang::bay,
            "suwon" => k12_suwon::bay,
            "cheonan" => k12_cheonan::bay,
            "eulji" => k12_eulji::bay,
            "gangnam" => k12_gangnam::bay,
            "sadang" => k12_sadang::bay,
            "hongdae" => k12_hongdae::bay,
            "branch" => k12_branch::bay,
            _ => unreachable!(),
        }) as usize
    }

    #[test]
    fn every_line_one_and_two_stop_is_routed_or_deliberately_excluded() {
        // K2 stations with their own dedicated halls keep only those.
        let dedicated = [
            "209", "210", "211", "212", "213", "214", "215", "231", "232", "233", "237",
        ];
        let mut routed = 0;
        for route in Route::catalog() {
            if !route.code.starts_with("K1") && !route.code.starts_with("K2") {
                continue;
            }
            for stop in &route.stops {
                let want = expected(&route.code, &stop.code);
                assert_eq!(
                    id(k12_bay(&route.code, &stop.code)),
                    want.map(module),
                    "{} {} -> {:?}",
                    route.code,
                    stop.code,
                    want
                );
                if want.is_some() {
                    routed += 1;
                } else {
                    assert!(
                        route.code == "K2" && dedicated.contains(&stop.code.as_str()),
                        "{} {} has no K12 group",
                        route.code,
                        stop.code
                    );
                }
            }
        }
        assert!(routed > 0);
    }

    #[test]
    fn branch_dressing_keeps_to_branch_faces() {
        let catalog = Route::catalog();
        for route in catalog
            .iter()
            .filter(|r| matches!(r.code.as_str(), "K2" | "K2S"))
        {
            let stop = route.stops.iter().find(|s| s.code == "211").unwrap();
            let f = seongsu::outer(route, stop.d);
            let raw = route.sample(stop.d).p;
            // K2 runs on the inner pair (face 2's track), K2S on the outer.
            let own = if route.code == "K2" { 2 } else { 0 };
            assert!(
                f.at(track_axis(f, own), 0., 0.).distance(raw) < 0.01,
                "{}",
                route.code
            );
        }
        assert!(k12_face("K2S", "211", 0) && k12_face("K2S", "211", 1));
        assert!(!k12_face("K2S", "211", 2) && !k12_face("K2S", "211", 3));
        // K2D uses one road at Sindorim in both directions: face 0 only.
        let ends: Vec<_> = catalog
            .iter()
            .filter(|r| r.code == "K2D")
            .map(|r| {
                r.sample(r.stops.iter().find(|s| s.code == "234").unwrap().d)
                    .p
            })
            .collect();
        assert_eq!(ends.len(), 2);
        assert!(ends[0].distance(ends[1]) < 0.05);
        assert!(k12_face("K2D", "234", 0) && !k12_face("K2D", "234", 1));
        assert!(k12_face("K2D", "234-1", 1) && k12_face("K2", "234", 1));
    }

    #[test]
    fn buried_aisle_lights_are_only_under_drawn_soffits() {
        for route in Route::catalog() {
            for stop in &route.stops {
                let roof = 6.89;
                let Some(y) = k12_soffit(&route.code, &stop.code, roof) else {
                    continue;
                };
                assert!(y < roof - 0.40, "{} {}", route.code, stop.code);
                let dress = k12_bay(&route.code, &stop.code).unwrap();
                let d = (stop.d / 5.).round() * 5.;
                let (a, b) = (route.sample(d), route.sample(d + 5.));
                let (edge, s) = (track_axis(a, 0) - a.side * 1.61, -a.side);
                let mut mesh = Mesh::default();
                dress(
                    &mut mesh, &route, stop, a, b, edge, s, 6.01, 1.13, roof, true, 4, false,
                );
                // Soffit vertices at the declared height must span the light
                // (1.665..1.855 m off the edge).
                let inset: Vec<f32> = mesh
                    .vertices
                    .iter()
                    .map(|v| Vec3::from(v.position) - a.p)
                    .filter(|p| (p.dot(a.up) - y).abs() < 0.002)
                    .map(|p| s * (p.dot(a.r) - edge))
                    .collect();
                let near = inset.iter().cloned().fold(f32::MAX, f32::min);
                let far = inset.iter().cloned().fold(f32::MIN, f32::max);
                assert!(
                    near <= 1.665 && far >= 1.855,
                    "{} {} soffit at {y}: {near}..{far}",
                    route.code,
                    stop.code
                );
            }
        }
    }

    #[test]
    fn north_replacements_drop_only_the_shared_roof_and_screen() {
        // Shared island roof and side-platform screen colours (station()).
        const ROOF: u32 = 0x77766f;
        const SCREEN: u32 = 0x698792;
        let has = |m: &Mesh, c: u32| m.vertices.iter().any(|v| v.color == c);
        let mut seen = [0; 4];
        let mut kept = [0; 2];
        for route in Route::catalog() {
            if !matches!(route.code.as_str(), "K1" | "K1S" | "K1D") {
                continue;
            }
            for stop in &route.stops {
                let Ok(n) = stop.code.parse::<u32>() else {
                    continue;
                };
                if !(101..=123).contains(&n) {
                    continue;
                }
                let f = route.sample(stop.d);
                let mut m = Mesh::default();
                station(&mut m, &route, stop);
                let tag = format!("{} {} {}", route.code, route.dir, stop.code);
                let roof = k12_north::replaces_roof(&route.code, &stop.code);
                let wall = k12_north::replaces_wall(&route.code, &stop.code)
                    || k12_dobong::replaces_wall(&route.code, &stop.code);
                if roof {
                    assert!(!has(&m, ROOF), "{tag}");
                    seen[0] += 1;
                } else if wall {
                    assert!(!has(&m, SCREEN), "{tag}");
                    seen[if stop.code == "109" { 1 } else { 2 }] += 1;
                } else if !f.tunnel && f.gap >= 6. && stop.side == f.side {
                    kept[0] += has(&m, ROOF) as usize;
                } else if !f.tunnel && f.gap >= 2. {
                    kept[1] += has(&m, SCREEN) as usize;
                }
                if roof || wall {
                    seen[3] += 1;
                }
            }
        }
        // 104 and 109 on K1/K1S both ways; 112 and 122 also on K1D.
        assert_eq!(seen, [4, 4, 12, 20]);
        // Neighbouring stations still draw the shared parts.
        assert!(kept.iter().all(|&n| n > 0), "{kept:?}");
    }

    #[test]
    fn every_line_one_and_two_station_builds_with_k12_dressing() {
        let mut drawn: HashMap<usize, usize> = HashMap::new();
        for route in Route::catalog() {
            if !route.code.starts_with("K1") && !route.code.starts_with("K2") {
                continue;
            }
            for stop in &route.stops {
                let Some(dress) = k12_bay(&route.code, &stop.code) else {
                    continue;
                };
                let mut mesh = Mesh::default();
                station(&mut mesh, &route, stop);
                for v in &mesh.vertices {
                    assert!(
                        v.position.iter().all(|c| c.is_finite()),
                        "{} {}",
                        route.code,
                        stop.code
                    );
                }
                // The module alone, on the middle bay of both faces.
                let d = (stop.d / 5.).round() * 5.;
                let (a, b) = (route.sample(d), route.sample(d + 5.));
                let mut extra = Mesh::default();
                for (k, side) in [(0, -a.side), (1, a.side)] {
                    let edge = track_axis(a, k) + side * 1.61;
                    dress(
                        &mut extra,
                        &route,
                        stop,
                        a,
                        b,
                        edge,
                        side,
                        6.01,
                        1.13,
                        OUTDOOR_ROOF,
                        true,
                        4,
                        false,
                    );
                }
                *drawn.entry(dress as usize).or_default() += extra.vertices.len();
            }
        }
        for (name, f) in [
            ("north", k12_north::bay as K12Bay),
            ("dobong", k12_dobong::bay),
            ("central", k12_central::bay),
            ("bucheon", k12_bucheon::bay),
            ("incheon", k12_incheon::bay),
            ("anyang", k12_anyang::bay),
            ("eulji", k12_eulji::bay),
            ("sadang", k12_sadang::bay),
            ("gangnam", k12_gangnam::bay),
            ("hongdae", k12_hongdae::bay),
            ("yongsan", k12_yongsan::bay),
            ("suwon", k12_suwon::bay),
            ("branch", k12_branch::bay),
            ("cheonan", k12_cheonan::bay),
        ] {
            assert!(
                drawn.get(&(f as usize)).copied().unwrap_or(0) > 0,
                "{name} drew nothing"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jayang_and_sinnae_eaves_span_every_platform_bay() {
        let mut runs = 0;
        for route in Route::catalog() {
            // Outermost roof joint relative to each running track.
            let (code, reach, height) = match route.code.as_str() {
                "K7" => ("728", 1.61 + 7.71, 3.86),
                "K6" => ("648", 1.61 + 6.01 + 0.28, OUTDOOR_ROOF - 0.04),
                _ => continue,
            };
            let stop = route.stops.iter().find(|s| s.code == code).unwrap();
            let mut mesh = Mesh::default();
            assert!(station(&mut mesh, &route, stop));
            let start = ((stop.d - stop.length * 0.5) / 5.).round() * 5.;
            for i in 0..(stop.length / 5.).round() as usize {
                let d = start + 5. * i as f32;
                for k in 0..2 {
                    let joint = |f: Frame| {
                        let side = if k == 0 { -f.side } else { f.side };
                        f.at(track_axis(f, k) + side * reach, height, 0.)
                    };
                    let ends = [joint(route.sample(d)), joint(route.sample(d + 5.))];
                    assert!(
                        mesh.vertices.chunks_exact(4).any(|quad| {
                            ends.iter().all(|p| {
                                quad.iter()
                                    .any(|v| p.distance(Vec3::from(v.position)) < 0.01)
                            })
                        }),
                        "{code} direction {} face {k} bay {i}",
                        route.dir
                    );
                }
            }
            runs += 1;
        }
        assert_eq!(runs, 4);
    }

    #[test]
    fn detailed_bays_match_both_directions_and_platform_layouts() {
        let mut count = 0;
        for route in Route::catalog() {
            let expected: &[&str] = match route.code.as_str() {
                "K1" | "K1S" | "K1D" => &["127", "128", "130", "131"],
                "K2" => &[
                    "210", "212", "213", "214", "215", "231", "232", "233", "237",
                ],
                "K2S" => &["211-1"],
                "K3" => &["327", "328", "331", "350"],
                "Ke" => &["A11"],
                "Kb" => &["I201", "I202"],
                _ => &[],
            };
            let mut found = 0;
            for stop in &route.stops {
                if platform_bay(&route.code, &stop.code).is_none() {
                    continue;
                }
                assert!(expected.contains(&stop.code.as_str()));
                let frame = route.sample(stop.d);
                assert_eq!(
                    frame.tunnel,
                    !matches!(route.code.as_str(), "K2" | "K2S" | "Kb")
                );
                assert_eq!(
                    frame.gap >= 6. && stop.side == frame.side,
                    matches!(stop.code.as_str(), "327" | "328" | "331" | "A11")
                );
                found += 1;
            }
            assert_eq!(found, expected.len(), "{} {}", route.code, route.dir);
            count += found;
        }
        assert_eq!(count, 2 * (3 * 4 + 10 + 4 + 1 + 2));
    }
}
