//! Order in which a window of scenery is put together.
use super::*;

/// What `build` actually emitted for one 5 m slice. Test builds only.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SpanTrace {
    pub d: f32,
    pub river: bool,
    pub walled: bool,
    pub custom_bridge: bool,
    pub jamsil: bool,
    /// `railway_bridge` or `jamsil::bridge` added geometry.
    pub truss: bool,
    /// Vertices `noise::screen` added.
    pub screen: usize,
}

#[cfg(test)]
thread_local! {
    pub(crate) static SPAN_TRACE: std::cell::RefCell<Option<Vec<SpanTrace>>> =
        const { std::cell::RefCell::new(None) };
}

/// A noise run overlaps the 5 m slice starting at `d`.
fn surveyed_screen(route: &Route, d: f32) -> bool {
    route.noise.iter().any(|r| r.first < d + 5. && r.last > d)
}

pub fn build(m: &mut Mesh, route: &Route, start: f32, end: f32, eye: Option<Vec3>) -> Vec<usize> {
    let mut moving = Vec::new();
    if !start.is_finite() || !end.is_finite() || end <= start {
        return moving;
    }
    // Terminal routes have only 240 m of extrapolated samples. Use the
    // mapped yard to its actual buffer stops, not the clamped tangent.
    let (mut start, mut end) = (start, end);
    if route.code == "K2S"
        && let Some(yard) = &route.east_yard
    {
        let far = yard.start + yard.sign * 5. * (yard.rows.len() - 1) as f32;
        if start <= yard.start && end >= yard.start {
            if yard.sign < 0. {
                start = far
            } else {
                end = far
            }
        }
    }
    let lo = (start / 5.).floor() as i32;
    let hi = (end / 5.).ceil() as i32;
    let bubal = route.stops.iter().find(|s| bubal::matches(route, s));
    let envelope = |f, d| bubal.map_or(f, |stop| bubal::outer(f, stop, d));
    let yards: Vec<_> = route
        .stops
        .iter()
        .filter(|s| !s.aprons.is_empty())
        .collect();
    let mut samples = (lo..=hi)
        .step_by(4)
        .filter(|i| {
            route
                .east_yard
                .as_ref()
                .is_none_or(|y| y.bay(*i as f32 * 5.).is_none())
        })
        .map(|i| {
            let d = i as f32 * 5.;
            let f = envelope(seongsu::outer(route, d), d);
            yards
                .iter()
                .find(|s| (d - s.d).abs() <= s.length * 0.5 + 15.)
                .map_or(f, |s| k1_sindorim_guro::clearance(f, s))
        })
        .collect::<Vec<_>>();
    let junctions = route.seongsu.iter().chain(route.east_yard.iter());
    for junction in junctions.clone() {
        junction.clearance(&mut samples, start, end);
    }
    let guro = guro_junction::find(route);
    if let Some(guro) = guro {
        guro.clearance(&mut samples, start, end);
    }
    let surface = samples.iter().any(|f| !f.tunnel);
    let land = Land::new(route, samples, start, end);
    if surface || eye.is_some() {
        landscape(
            m,
            &land,
            route,
            City {
                eye,
                buried: !surface,
            },
        );
    }
    if surface {
        kj_hoeryong_city_hall::build(m, route, &land, start, end);
        k12_central_runs::draw(m, route, start, end);
        k12_north_runs::draw(m, route, start, end);
        k12_incheon_runs::draw(m, route, start, end);
        k12_gyeongbu_runs::draw(m, route, start, end);
        k12_south_runs::draw(m, route, start, end);
        noryangjin_market::build(m, route, &land);
        ttukseom::build(m, &land);
        parked::build(m, &land);
        match route.code.as_str() {
            "Kc" => yangsu::bridge(m, &land),
            "Kd" => sorae::build(m, &land),
            _ => {}
        }
    }
    let mut stops = Vec::new();
    for (index, s) in route.stops.iter().enumerate() {
        if s.d + s.length * 0.5 < start || s.d - s.length * 0.5 > end {
            continue;
        }
        stops.push(s);
        if station(m, route, s) {
            moving.push(index);
        }
        if surface {
            landmark(m, route, s, &land)
        }
    }
    let end_buffer = route.length + route.car_length * route.cars as f32 * 0.5 + 18.;
    if start < end_buffer
        && end_buffer < end
        && route.code != "K2"
        && !(route.code == "K2S" && route.dir == -1)
    {
        buffer_stop(m, route.sample(end_buffer))
    }
    let code = route.code.as_str();
    let seongsu = route.stops.iter().find(|s| seongsu::matches(route, s));
    let near_split = |d: f32| seongsu.is_some_and(|s| (s.d - d).abs() < 280.);
    let jayang = route.stops.iter().find(|s| code == "K7" && s.code == "728");
    let sari = route
        .stops
        .iter()
        .find(|s| code == "Kd" && s.code == "K250");
    let rigid =
        |f: Frame, d: f32| f.tunnel || code == "Kg" || sari.is_some_and(|s| (s.d - d).abs() < 284.);
    let sample = |s: f32| {
        let mut f = seongsu::outer(route, s);
        if f.wire > 0. {
            f.wire = (-4..=4)
                .map(|k| route.sample(s + k as f32 * 5.).wire)
                .sum::<f32>()
                / 9.;
        }
        f
    };
    let north = route
        .stops
        .iter()
        .find(|s| code.starts_with("K1") && s.code == "135")
        .map(|s| s.d + route.dir as f32 * 995.4);
    if let Some(north) = north {
        adjacent_bridges(m, route, north, start, end)
    }
    let upper_deck = yeongjong::lower_decks(m, route, start, end);
    let dongjak = dongjak_bridge::draw(m, route, &land, start, end);
    let gapyeong = gapyeong::draw(m, route, &land, start, end);
    k4_twist::draw(m, route, start, end);
    let ungilsan = route
        .stops
        .iter()
        .find(|s| code == "Kc" && s.code == "K129");
    let mut raised = false;
    for i in lo..hi {
        let d = i as f32 * 5.;
        if let Some((junction, bay)) = junctions
            .clone()
            .find_map(|j| j.bay(d + 2.5).map(|i| (j, i)))
        {
            junction.draw(m, &land, bay);
            raised = true;
            continue;
        }
        if let Some(guro) = guro.filter(|g| g.contains(d + 2.5)) {
            guro.draw(m, &land, route, d);
            raised = true;
            continue;
        }
        let (a, b) = k4_twist::segment(route, d, sample(d), sample(d + 5.));
        let (outer_a, outer_b) = (envelope(a, d), envelope(b, d + 5.));
        let passing = outer_a.gap > a.gap || outer_b.gap > b.gap;
        let inner = near_split(d + 2.5) && (seongsu::split(a) > 0. || seongsu::split(b) > 0.);
        let throat = land.campus.is_some()
            && (1000.0..1038.).contains(&a.p.z)
            && hanyang::patch(a.p.x, a.p.z);
        let indoor = a.tunnel || throat;
        let station = stops
            .iter()
            .find(|s| ((s.d - d) - 2.5).abs() <= s.length * 0.5);
        let platform = station.is_some();
        let cheongdam = jayang.filter(|s| (85.0..990.0).contains(&((d - s.d) * route.dir as f32)));
        let river_crossing = north.map_or(-1., |n| (d - n) * route.dir as f32);
        let hangang = (0.0..1111.0).contains(&river_crossing);
        let jamsil = jamsil::contains(code, a, b);
        let dongho = !platform && dongho::contains(code, a, b);
        let on_dongjak = dongjak.contains(&(d + 2.5));
        let on_gapyeong = gapyeong.contains(&(d + 2.5));
        let dangsan = !indoor && !platform && dangsan::draw(m, route, d, a, b, &land);
        let covered = cheongdam.is_some() || upper_deck.contains(&(d + 2.5));
        let anyang = anyang::contains(code, a, b);
        let yangsu = ungilsan.is_some_and(|stop| yangsu::segment(m, route, stop.d, d, a, b, &land));
        let changdong = station.is_some_and(|s| k4_changdong::upper(route, s));
        let custom_bridge = on_dongjak || on_gapyeong || dangsan || yangsu;
        let crossing = covered || hangang || jamsil || dongho || anyang || custom_bridge;
        let viaduct = !indoor && surface && (land.raised(a) || crossing);
        let river = viaduct && land.wet(a);
        // docs/noise-walls/k2-east.md: line 2 crosses Jungnangcheon on a
        // walled girder deck, which the web draws without a water span.
        // Named crossings such as Jamsil and Dangsan stay open. Other
        // lines keep their riveted trusses (the Hantan approach on K1).
        let walled = river && code.starts_with("K2") && surveyed_screen(route, d);
        #[cfg(test)]
        let mut trace = SpanTrace {
            d,
            river,
            walled,
            custom_bridge,
            jamsil,
            ..SpanTrace::default()
        };
        if !dangsan {
            base(
                m,
                outer_a,
                outer_b,
                viaduct || indoor,
                platform || indoor || hangang,
            );
            if hangang {
                han_rail::walkway(m, a, b);
            }
        }
        if !passing && !indoor && !b.tunnel && !viaduct && !platform && a.gap.max(b.gap) < 6. {
            verge(m, a, b, &land);
        }
        if code == "Kp" {
            maglev::guideway(m, a, b, 0., 0.);
            if a.gap.max(b.gap) > 0.1 {
                maglev::guideway(m, a, b, offset(a), offset(b));
            }
        } else {
            // The single-track bores have a ballasted bed (2018 photograph).
            let slab = indoor && !k4_twist::bore(route, d);
            track(m, a, b, 0., slab, hash(i, 1));
            if a.gap.max(b.gap) > 0.1 {
                track(m, a, b, 1., indoor, hash(i, 2));
            }
            k1_gyeongin::tracks(m, route, d, a, b, indoor, i);
            if inner {
                let (a, b) = (seongsu::inner(a), seongsu::inner(b));
                track(m, a, b, 0., indoor, hash(i, 3));
                track(m, a, b, 1., indoor, hash(i, 4));
            } else if passing {
                track(m, outer_a, outer_b, 0., indoor, hash(i, 3));
                track(m, outer_a, outer_b, 1., indoor, hash(i, 4));
            }
        }
        if viaduct && dongho {
            dongho::segment(m, &land, a, b);
        } else if viaduct && !custom_bridge && !changdong {
            if let Some(stop) = cheongdam {
                cheongdam::segment(m, &land, route, stop, d, a, b);
            } else if (!raised || i.rem_euclid(8) == 0)
                && !samdong::clear_span(a)
                && !oksu_exterior::platform(code, station.copied())
            {
                pier(m, &land, outer_a, river, platform && !passing)
            }
            #[cfg(test)]
            let before = m.vertices.len();
            if jamsil {
                jamsil::bridge(m, a, b, i)
            } else if hangang && river_crossing >= 500. {
                han_rail::segment(m, route, d, river_crossing, eye)
            } else if covered || (river && !walled && !hangang && !anyang && code != "Ke") {
                railway_bridge(m, a, b, &route.code, i)
            }
            #[cfg(test)]
            {
                trace.truss = m.vertices.len() > before;
            }
        }
        raised = viaduct;
        if indoor && !platform {
            let portal = !throat && (!route.sample(d - 5.).tunnel || !b.tunnel);
            let round = matches!(
                route.code.as_str(),
                "K9" | "K9X" | "Kg" | "Ke" | "Ko" | "Ki" | "Kc" | "Kf" | "Kh"
            );
            if k4_twist::bore(route, d) {
                k4_twist_finish::draw(m, route, a, b, i)
            } else {
                tunnel(m, a, b, i, round, portal)
            }
        }
        if !indoor && !b.tunnel && (!river || walled) && !crossing && !platform {
            #[cfg(test)]
            let before = m.vertices.len();
            noise::screen(m, route, &land, outer_a, outer_b, d);
            #[cfg(test)]
            {
                trace.screen = m.vertices.len() - before;
            }
        }
        #[cfg(test)]
        SPAN_TRACE.with(|log| {
            if let Some(log) = log.borrow_mut().as_mut() {
                log.push(trace)
            }
        });
        if !indoor
            && !platform
            && i.rem_euclid(74) == 9
            && matches!(
                route.code.as_str(),
                "K1" | "K1S" | "K1D" | "K1G" | "Kc" | "Kf" | "Kd"
            )
        {
            marker(m, a, &route.code)
        }
        if code == "Kp" {
            continue;
        }
        if a.wire <= 0. || matches!(code, "Kb" | "Kj" | "KjD" | "Kk" | "Kl" | "Km" | "Kn") {
            third_rail(m, a, b, i)
        } else if !k4_twist::bore(route, d) {
            // One portal spans all four roads, including the approach tapers.
            let insets = if passing {
                Some([(outer_a.gap - a.gap) * 0.5, (outer_b.gap - b.gap) * 0.5])
            } else if inner {
                Some([seongsu::split(a), seongsu::split(b)])
            } else {
                None
            };
            overhead(
                m,
                outer_a,
                outer_b,
                d,
                indoor || covered,
                platform,
                rigid(a, d),
                rigid(b, d + 5.),
                insets,
                code == "K3" && station.is_some_and(|s| s.code == "331"),
                on_gapyeong,
            )
        }
    }
    if code == "Kp" {
        return moving;
    }
    let focus = (start + end) * 0.5;
    for i in (start / TIE_PITCH).floor() as i32..(end / TIE_PITCH).ceil() as i32 {
        let d = i as f32 * TIE_PITCH;
        if junctions.clone().any(|j| j.bay(d).is_some()) || guro.is_some_and(|g| g.contains(d)) {
            continue;
        }
        let f = seongsu::outer(route, d);
        let near = (d - focus).abs() < 360.;
        sleeper(m, f, i, near);
        let outer = envelope(f, d);
        if outer.gap - f.gap > 4.96 {
            sleeper(m, outer, i, near);
        }
        if near_split(d) && seongsu::split(f) > 2.48 {
            sleeper(m, seongsu::inner(f), i, near);
        }
        k1_gyeongin::ties(m, route, f, d, i, near);
    }
    moving
}

#[cfg(test)]
mod span_trace_tests {
    //! Run the real `build` mesh path and check what each 5 m slice emitted.
    use super::*;

    fn traced(route: &Route, from: &str, to: &str, margin: f32) -> Vec<SpanTrace> {
        let at = |code: &str| route.stops.iter().find(|s| s.code == code).unwrap().d;
        let (a, b) = (at(from), at(to));
        let (start, end) = (a.min(b) - margin, a.max(b) + margin);
        SPAN_TRACE.with(|log| *log.borrow_mut() = Some(Vec::new()));
        let mut d = start;
        while d < end {
            let mut m = Mesh::default();
            build(&mut m, route, d, (d + 400.).min(end), None);
            assert!(!m.vertices.is_empty(), "{} {d}", route.code);
            d += 400.;
        }
        SPAN_TRACE.with(|log| log.borrow_mut().take().unwrap())
    }

    fn routes(code: &str) -> impl Iterator<Item = Route> {
        Route::catalog().into_iter().filter(move |r| r.code == code)
    }

    #[test]
    fn jungnang_girder_draws_screens_without_a_truss() {
        // docs/noise-walls/k2-east.md: walled girder deck after Hanyang.
        for route in routes("K2") {
            let spans = traced(&route, "209", "210", 0.);
            let deck: Vec<_> = spans.iter().filter(|t| t.river).collect();
            assert!(deck.len() >= 15, "{} {}", route.dir, deck.len());
            for t in deck {
                assert!(t.walled && !t.truss && t.screen > 0, "{} {t:?}", route.dir);
            }
        }
    }

    #[test]
    fn jamsil_and_dangsan_bridges_stay_open() {
        for route in routes("K2") {
            let jamsil: Vec<_> = traced(&route, "214", "215", 0.)
                .into_iter()
                .filter(|t| t.jamsil)
                .collect();
            assert!(jamsil.len() >= 200, "{} {}", route.dir, jamsil.len());
            assert!(jamsil.iter().all(|t| t.truss && !t.walled && t.screen == 0));
            let dangsan: Vec<_> = traced(&route, "237", "238", 0.)
                .into_iter()
                .filter(|t| t.custom_bridge)
                .collect();
            assert!(dangsan.len() >= 200, "{} {}", route.dir, dangsan.len());
            assert!(
                dangsan
                    .iter()
                    .all(|t| !t.truss && !t.walled && t.screen == 0)
            );
        }
    }

    #[test]
    fn gapyeong_custom_bridge_has_no_screens() {
        for route in routes("Kf") {
            let spans: Vec<_> = traced(&route, "P133", "P135", 0.)
                .into_iter()
                .filter(|t| t.custom_bridge)
                .collect();
            assert!(spans.len() >= 300, "{} {}", route.dir, spans.len());
            assert!(spans.iter().all(|t| !t.truss && !t.walled && t.screen == 0));
        }
    }

    #[test]
    fn hantan_and_han_crossings_keep_trusses_on_line_1() {
        for route in routes("K1") {
            let hantan: Vec<_> = traced(&route, "100-2", "100-1", 0.)
                .into_iter()
                .filter(|t| t.river)
                .collect();
            assert!(hantan.len() >= 40, "{} {}", route.dir, hantan.len());
            assert!(hantan.iter().all(|t| t.truss && !t.walled && t.screen == 0));
            let han: Vec<_> = traced(&route, "136", "135", 0.)
                .into_iter()
                .filter(|t| t.river)
                .collect();
            assert!(han.len() >= 150, "{} {}", route.dir, han.len());
            assert!(han.iter().any(|t| t.truss));
            assert!(han.iter().all(|t| !t.walled && t.screen == 0));
        }
    }

    #[test]
    fn guro_and_sindorim_platforms_stay_unscreened() {
        for route in routes("K1") {
            for code in ["140", "141"] {
                let stop = route.stops.iter().find(|s| s.code == code).unwrap();
                let half = stop.length * 0.5 - 5.;
                let spans: Vec<_> = traced(&route, code, code, half + 10.)
                    .into_iter()
                    .filter(|t| (t.d + 2.5 - stop.d).abs() < half)
                    .collect();
                assert!(spans.len() >= 10, "{code} {}", route.dir);
                assert!(spans.iter().all(|t| t.screen == 0 && !t.walled), "{code}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jungnang_girder_keeps_screens_while_jamsil_bridge_stays_open() {
        // docs/noise-walls/k2-east.md: both sides of the Jungnangcheon deck
        // after Hanyang carry walls; the Jamsil railway bridge body is open.
        for route in Route::catalog().iter().filter(|r| r.code == "K2") {
            let at = |code: &str| route.stops.iter().find(|s| s.code == code).unwrap().d;
            let lerp = |a: &str, b: &str, t: f32| at(a) + (at(b) - at(a)) * t;
            for t in [0.26, 0.3, 0.34] {
                let d = lerp("209", "210", t);
                assert!(surveyed_screen(route, d), "{} {t}", route.dir);
                let sides: Vec<f32> = route
                    .noise
                    .iter()
                    .filter(|r| r.first < d && r.last > d)
                    .map(|r| r.side)
                    .collect();
                assert!(
                    sides.contains(&-1.) && sides.contains(&1.),
                    "{} {t}",
                    route.dir
                );
            }
            for t in [0.2, 0.45, 0.7] {
                assert!(
                    !surveyed_screen(route, lerp("214", "215", t)),
                    "{} {t}",
                    route.dir
                );
            }
        }
    }
}
