//! Renders into memory. No test opens an output queue.
use super::{engine::Engine, *};
use crate::View;
use serde_json::json;

const HZ: usize = RATE as usize;

struct Listener {
    engine: Engine,
    ride: drive::Ride,
    drive: Drive,
    route: Route,
}

impl Listener {
    /// Heard from the first frame on.
    fn new(code: &str) -> Self {
        let route = Route::catalog()
            .into_iter()
            .find(|r| r.code == code && r.dir == 1)
            .unwrap();
        let mut listener = Self {
            engine: Engine::new(),
            ride: drive::Ride::default(),
            drive: Drive::new(&route.stops[route.default_stop]),
            route,
        };
        listener.frame();
        listener
    }
    fn frame(&mut self) {
        for command in self.ride.step(&self.drive, &self.route, 0.74) {
            self.engine.receive(command);
        }
    }
    fn samples(&mut self, frames: usize) -> Vec<f32> {
        let mut stereo = vec![0.; frames * 2];
        self.engine.render(&mut stereo, &local::Bank::default());
        assert!(stereo.iter().all(|x| x.is_finite() && x.abs() < 1.));
        stereo.into_iter().step_by(2).collect()
    }
    // Simulate and draw `hz` times a second. A frame follows the sound of the
    // time it took, as in the app.
    fn listen(&mut self, seconds: f64, hz: usize) -> Vec<f32> {
        let mut out = Vec::new();
        for _ in 0..(seconds * hz as f64) as usize {
            out.extend(self.samples(HZ / hz));
            self.drive.advance(&self.route, 1. / hz as f64);
            self.frame();
        }
        out
    }
}

fn tone(samples: &[f32], hz: f32) -> f32 {
    let (mut x, mut y) = (0., 0.);
    for (i, &v) in samples.iter().enumerate() {
        let (s, c) = (i as f32 / RATE * std::f32::consts::TAU * hz).sin_cos();
        x += v * s;
        y += v * c;
    }
    2. * x.hypot(y) / samples.len() as f32
}
fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt()
}
fn at(samples: &[f32], from: f64, to: f64) -> &[f32] {
    &samples[(from * HZ as f64) as usize..(to * HZ as f64) as usize]
}

#[test]
fn simulator_is_silent_unless_audio_is_requested() {
    // (simulator, SEOUL_MUTE, SEOUL_AUDIO)
    assert!(silence(true, false, false));
    assert!(!silence(true, false, true));
    assert!(silence(true, true, true));
    assert!(!silence(false, false, false));
    assert!(silence(false, true, false));
}

#[test]
fn closing_warning_is_heard_before_the_departure_buzzer() {
    for (code, hz) in [("K1", 541.), ("K2", 823.), ("K7", 836.), ("Ke", 532.)] {
        // The event loop draws a standing train only once a second.
        for rate in [60, 1] {
            let mut l = Listener::new(code);
            l.drive.buzzer = 0.;
            l.drive.doors = true;
            l.listen(3., rate);
            l.drive.doors = false;
            l.drive.buzzer = 0.8;
            l.frame();
            let x = l.listen(6., rate);
            let warning = tone(at(&x, 0.95, 1.4), hz);
            assert!(warning > 0.01, "{code} {rate} Hz: {warning}");
            assert!(tone(at(&x, 0.3, 0.8), hz) < 0.2 * warning, "{code}");
            let buzzer = tone(at(&x, 3.65, 4.35), 420.);
            assert!(buzzer > 0.03, "{code} {rate} Hz: {buzzer}");
            for (from, to) in [(0.1, 0.8), (2.6, 3.5), (4.5, 5.5)] {
                assert!(tone(at(&x, from, to), 420.) < 0.1 * buzzer, "{code} {from}");
            }
        }
    }
}

#[test]
fn opening_has_no_warning_and_departure_cancels_the_buzzer() {
    let mut l = Listener::new("K3");
    l.listen(1., 60);
    l.drive.doors = true;
    let open = l.listen(3., 60);
    assert!(tone(at(&open, 0.95, 1.4), 823.) < 0.003);
    assert!(rms(at(&open, 0.2, 2.)) > 0.01);
    l.drive.doors = false;
    l.listen(1., 60);
    l.drive.notch = 5;
    let away = l.listen(5., 60);
    assert!(l.drive.speed > 2.);
    assert!(tone(at(&away, 2.65, 3.35), 420.) < 0.005);
}

#[test]
fn pause_fades_out_and_a_lost_heartbeat_stops_a_moving_train() {
    let mut l = Listener::new("K3");
    l.drive.position += 600.;
    l.drive.speed = 15.;
    assert!(rms(&l.listen(1., 60)) > 0.01);
    l.drive.paused = true;
    l.frame();
    let paused = l.samples(HZ);
    assert!(rms(&paused[..300]) > 0.001);
    assert!(paused[HZ / 2..].iter().all(|x| *x == 0.));
    l.drive.paused = false;
    assert!(rms(&l.listen(1., 60)) > 0.01);
    let lost = l.samples(2 * HZ);
    assert!(rms(at(&lost, 0., 0.8)) > 0.01);
    assert!(at(&lost, 1.2, 2.).iter().all(|x| *x == 0.));
}

#[test]
fn distant_drone_hears_less_than_the_track_side() {
    let level = |view| {
        let mut l = Listener::new("K3");
        l.drive.position += 600.;
        l.drive.speed = 15.;
        l.drive.view(view);
        rms(&l.listen(1.5, 60))
    };
    let (near, far) = (level(View::Chase), level(View::Drone));
    assert!(far > 0.001 && far < 0.8 * near, "{near} {far}");
}

#[test]
fn a_new_route_replaces_the_mixer_on_the_app_thread() {
    let mut l = Listener::new("K3");
    l.listen(0.5, 60);
    assert!(l.engine.retired.is_empty());
    l.drive.position += 2000.;
    l.listen(0.5, 60);
    assert_eq!(l.engine.retired.len(), 1);
}

#[test]
fn transfer_music_starts_follows_volume_and_stops() {
    let mut engine = Engine::new();
    let mut play = |commands: Vec<Command>, frames: usize| {
        commands.into_iter().for_each(|c| engine.receive(c));
        let mut out = vec![0.; frames * 2];
        engine.render(&mut out, &local::Bank::default());
        out
    };
    let flat = || Arc::new([vec![0.5; 24000], vec![0.25; 24000]]);
    let tune = |id| {
        Command::Music(music::Tune {
            id,
            volume: 0.8,
            hz: 24000.,
            channels: flat(),
        })
    };
    let out = play(vec![tune(1)], 4800);
    assert!((out[0] - 0.4).abs() < 1e-6 && (out[1] - 0.2).abs() < 1e-6);
    let volume = |id, v, s| decode(&json!({"type":"music-volume","id":id,"volume":v,"seconds":s}));
    let out = play(
        vec![volume(2, 0., 0.).unwrap(), volume(1, 0.4, 0.01).unwrap()],
        4800,
    );
    assert!((out[9598] - 0.2).abs() < 1e-4);
    let stop = decode(&json!({"type":"music-stop","id":1,"seconds":0.02})).unwrap();
    let out = play(vec![stop], 4800);
    assert!(out[200] > 0.05 && out[2000..].iter().all(|x| *x == 0.));
    // A cue of one second lasts one second.
    let out = play(vec![tune(3)], 2 * HZ);
    assert!(out[2 * HZ - 8] > 0.39 && out[2 * HZ + 8..].iter().all(|x| *x == 0.));
    for korail in [false, true] {
        play_transfer(korail, 0.5);
    }
    let cues: Vec<_> = CUES.lock().unwrap().drain(..).collect();
    let levels: Vec<_> = cues
        .iter()
        .filter_map(|c| match c {
            Command::Music(t) => Some((t.channels[0].len(), rms(&t.channels[0]))),
            _ => None,
        })
        .collect();
    assert_eq!(levels.len(), 2);
    assert!(levels.iter().all(|&(n, level)| n == 192000 && level > 0.01));
}

#[test]
fn messages_of_the_web_page_drive_the_same_engine() {
    let mut engine = Engine::new();
    let frame = |at: f64, notch: i32| {
        json!({"type":"frame","at":at,"speed":5.0,"position":1000.0 + 5. * at,"camera":"cab",
            "half":100,"earOffset":98,"passing":null,"rate":1,"paused":false,"volume":0.74,
            "station":0,"clearance":300,"tunnel":1,"curve":0,"power":f64::from(notch) / 5.,
            "brake":0,"regen":0,"air":0,"cutOut":false,"carIndex":0,"motor":false,"cylinder":0,
            "side":-1,"doors":0,"drive":true,"notch":notch})
    };
    for m in [
        json!({"type":"open","code":"K1","length":20,"number":"312025"}),
        frame(0., 5),
        json!({"type":"event","name":"depart","at":0,"side":1}),
    ] {
        engine.receive(decode(&m).unwrap_or_else(|| panic!("{m}")));
    }
    let mut out = Vec::new();
    for i in 1..=60 {
        engine.receive(decode(&frame(f64::from(i) / 60., 5)).unwrap());
        let mut block = vec![0.; 2 * HZ / 60];
        engine.render(&mut block, &local::Bank::default());
        out.extend(block.into_iter().step_by(2));
    }
    assert!(tone(&out[HZ / 2..], 1300.) > 0.003);
    engine.receive(decode(&json!({"type":"dispose"})).unwrap());
    let mut block = vec![1.; 1024];
    engine.render(&mut block, &local::Bank::default());
    assert!(block.iter().all(|x| *x == 0.));
    for bad in [
        json!({}),
        json!({"type":"frame"}),
        json!({"type":"speak","id":1}),
        json!({"type":"open","code":"","length":20}),
        json!({"type":"event","name":"derail","at":0,"side":1}),
    ] {
        assert!(decode(&bad).is_none(), "{bad}");
    }
}
