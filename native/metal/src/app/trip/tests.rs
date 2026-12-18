//! The driving rules of the old keyboard tests, on the web simulation.
use super::*;
use crate::sim::page::tests::{large_stack, public};
use crate::{Drive, View};

fn session(code: &str, station: &str) -> Game {
    let routes = Arc::new(Route::catalog());
    let key = routes
        .iter()
        .position(|r| r.code == code && r.dir == 1)
        .unwrap();
    let stop = routes[key]
        .stops
        .iter()
        .position(|s| s.name == station)
        .unwrap();
    assert!(public().is_dir());
    let mut drive = Drive::new(&routes[key].stops[stop]);
    drive.muted = true;
    let mut game = Game::new(routes, key, stop, drive, true, false);
    game.connect();
    game.depart();
    assert!(game.page_running() && game.continuous());
    game
}
fn run(g: &mut Game, seconds: f64) {
    for _ in 0..(seconds * 60.).round() as usize {
        g.tick(1. / 60.);
    }
}
fn tap(g: &mut Game, k: KeyCode) {
    g.keyboard(k, true, false);
    g.keyboard(k, false, false);
    g.tick(0.001);
}
fn hold(g: &mut Game, k: KeyCode, seconds: f64) {
    g.keyboard(k, true, false);
    run(g, seconds);
    g.keyboard(k, false, false);
}
fn script(g: &mut Game, source: &str) -> String {
    let out = g.link.as_mut().unwrap().page.script(source);
    g.reflect(0.);
    out
}
fn close_doors(g: &mut Game) {
    assert!(g.drive.doors);
    tap(g, Space);
    run(g, 4.5);
    assert!(!g.drive.doors && g.drive.buzzer == 0.);
}

#[test]
fn departure_tone_reverser_and_brake_rules() {
    large_stack(|| {
        let mut g = session("K7", "청담");
        let start = g.drive.position;
        tap(&mut g, Space);
        run(&mut g, 3.8);
        assert!(g.drive.buzzer > 0. && !g.drive.doors);
        // Neither power nor automatic operation is queued by the tone.
        for k in [KeyW, KeyZ, KeyF] {
            g.keyboard(k, true, false);
            run(&mut g, 0.1);
        }
        run(&mut g, 1.5);
        assert_eq!((g.drive.notch, g.drive.position), (0, start));
        assert!(g.drive.ato.is_none() && g.drive.buzzer == 0.);
        for k in [KeyW, KeyZ, KeyF] {
            g.keyboard(k, false, false);
        }
        hold(&mut g, KeyW, 1.);
        assert_eq!(g.drive.notch, 5);
        run(&mut g, 8.);
        assert!(g.drive.position > start + 25.);
        tap(&mut g, ArrowDown);
        tap(&mut g, Space);
        assert!(g.drive.reverser == 1 && !g.drive.doors);
        hold(&mut g, KeyS, 4.);
        assert_eq!(g.drive.notch, -8, "holding never enters emergency");
        run(&mut g, 12.);
        assert_eq!(g.drive.speed, 0.);
        tap(&mut g, ArrowDown);
        assert_eq!(g.drive.reverser, 1, "braking blocks reversal");
        tap(&mut g, KeyN);
        tap(&mut g, ArrowDown);
        tap(&mut g, KeyW);
        assert_eq!((g.drive.reverser, g.drive.notch), (0, 0));
        tap(&mut g, ArrowDown);
        let stopped = g.drive.position;
        hold(&mut g, KeyW, 1.);
        run(&mut g, 5.);
        assert!(g.drive.position < stopped && g.drive.speed <= 5. / 3.6 + 1e-9);
        for (k, value) in [(Digit1, -9), (KeyN, 0), (KeyB, -9), (KeyN, 0), (Slash, -9)] {
            tap(&mut g, k);
            assert_eq!(g.drive.notch, value);
        }
    });
}

#[test]
fn stops_keep_position_and_controls_within_the_tolerance() {
    large_stack(|| {
        for (offset, aligned) in [(-1.24, true), (0.9, true), (-1.4, false)] {
            let mut g = session("K3", "옥수");
            close_doors(&mut g);
            tap(&mut g, KeyW);
            script(
                &mut g,
                &format!(
                    "(s=>{{s.position=s.target.d+({offset});s.speed=0;s.setNotch(-5)}})(game.current.sim)"
                ),
            );
            run(&mut g, 1.);
            let at = g.drive.position;
            tap(&mut g, Space);
            run(&mut g, 3.);
            assert_eq!(g.drive.doors, aligned, "{offset}");
            assert_eq!((g.drive.position, g.drive.notch), (at, -5));
        }
    });
}

#[test]
fn automatic_run_ends_at_the_next_station_with_closed_doors() {
    large_stack(|| {
        let mut g = session("K9X", "가양");
        close_doors(&mut g);
        tap(&mut g, KeyF);
        assert!(g.drive.ato.is_some());
        for _ in 0..600 {
            run(&mut g, 1.);
            if g.drive.ato.is_none() {
                break;
            }
        }
        let next = g.routes[g.key]
            .stops
            .iter()
            .find(|s| s.name == "염창")
            .unwrap();
        assert!((g.drive.position - f64::from(next.d)).abs() < 0.1);
        assert!(g.drive.speed == 0. && !g.drive.doors);
    });
}

#[test]
fn number_keys_select_the_web_views() {
    large_stack(|| {
        let mut g = session("K3", "옥수");
        for (k, name, view) in [
            (Digit3, "passenger", View::Saloon),
            (Numpad4, "window", View::Saloon),
            (Digit5, "exterior", View::Chase),
            (Digit6, "front", View::Front),
            (Digit8, "drone", View::Drone),
            (Numpad9, "free", View::Drone),
            (Digit0, "glide", View::Drone),
            (Digit2, "cab", View::Cab),
        ] {
            tap(&mut g, k);
            let status = &g.link.as_ref().unwrap().page.status;
            assert_eq!(status.view.as_ref().unwrap().mode, name);
            assert_eq!(g.drive.view, view);
            let r = &g.routes[g.key];
            let (eye, forward, up) = g.drive.camera(r);
            assert!(eye.is_finite() && forward.is_normalized() && up.is_normalized());
            let air = matches!(name, "drone" | "free" | "glide");
            assert_eq!(g.drive.detached_eye().is_some(), air);
            assert_eq!(g.drive.capture_distance(r).is_some(), air);
            if air {
                let d = g.drive.capture_distance(r).unwrap();
                assert!(eye.y > scenery::ground_at(r, d, eye.x, eye.z), "{name}");
            }
        }
    });
}

#[test]
fn pause_menu_and_native_screens_freeze_the_page() {
    large_stack(|| {
        let mut g = session("K3", "옥수");
        tap(&mut g, Escape);
        assert!(g.drive.paused && g.drive.pause_menu == Some(0) && !g.continuous());
        let elapsed = g.drive.elapsed;
        run(&mut g, 1.);
        assert_eq!(g.drive.elapsed, elapsed);
        g.page_action(10);
        g.tick(0.01);
        assert!(!g.drive.paused && g.drive.view == View::Drone);
        tap(&mut g, Tab);
        assert!(g.drive.menu && !g.continuous());
        run(&mut g, 5.);
        tap(&mut g, Escape);
        run(&mut g, 0.1);
        assert!(!g.drive.menu && !g.drive.paused);
        assert!(g.drive.elapsed < elapsed + 1.);
        // Confirming the selector starts a different service at its time.
        tap(&mut g, Tab);
        tap(&mut g, ArrowRight);
        for k in [Digit2, Digit1, Digit3, Digit0] {
            tap(&mut g, k);
        }
        tap(&mut g, Enter);
        assert!(g.page_running());
        assert_eq!(g.key, g.selection.0);
        assert!((g.drive.clock - 77400.).abs() < 1., "{}", g.drive.clock);
        // More than two seconds without a frame is a pause, not a jump.
        g.tick(5.);
        assert!(g.drive.paused);
    });
}

/// Renders the view of every number key, for a comparison with the browser.
#[test]
#[ignore = "set METAL_TRIP_CAPTURE_DIR to draw the live views on Metal"]
fn metal_trip_views() {
    let Some(out) = std::env::var_os("METAL_TRIP_CAPTURE_DIR").map(PathBuf::from) else {
        return;
    };
    large_stack(move || {
        std::fs::create_dir_all(&out).unwrap();
        let mut g = session("K3", "옥수");
        g.page_resize(winit::dpi::PhysicalSize::new(1440, 810), 1.);
        close_doors(&mut g);
        let mut renderer = crate::render::Renderer::new(None, 1440, 810);
        for (k, name) in [
            (Digit2, "cab"),
            (Digit3, "passenger"),
            (Digit4, "window"),
            (Digit5, "exterior"),
            (Digit6, "front"),
            (Digit8, "drone"),
            (Digit9, "free"),
            (Digit0, "glide"),
        ] {
            tap(&mut g, k);
            g.drive.hud = false;
            let file = out.join(format!("{name}.png"));
            renderer.draw(&g.routes, g.key, &g.drive, g.selection, Some(&file), None);
        }
        // Time per frame of the page alone, the cost added to every frame.
        tap(&mut g, Digit2);
        hold(&mut g, KeyW, 1.);
        let start = std::time::Instant::now();
        run(&mut g, 20.);
        println!("page tick {:?}", start.elapsed() / 1200);
    });
}
