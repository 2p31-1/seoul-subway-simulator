//! `--ride-sound <line> <1|-1> <station> <seconds> <file.wav> [--old-chime]
//! [--live] [--slow <seconds>] [--rain] [--cab] [--fall <0-100>] [--radio <words|words>]` rides with the ported simulation and writes
//! everything that is heard, the voices of this Mac included. No device is
//! opened and no web code runs. It is as fast as it can and waits for every
//! voice. With `--live` it runs by the clock and waits for none, as the game,
//! and `--slow` lets every line take so much longer to make. `--radio` lets the
//! control room and the driver speak in turns, after 3 seconds.
use super::*;
use seoul_port::{
    around::around,
    audio::Listener,
    course::Course,
    drive::fall::{Fall, USUAL},
    scene::world::view::{Mode as Camera, View},
    seoul::announcement_scripts::{Occasion, bulletin},
    seoul::environment::Weather,
    seoul::network::{Database, departure},
    simulation::Mode,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Default)]
struct How {
    old_chime: bool,
    live: bool,
    rain: bool,
    cab: bool,
    /// How hard it rains, 0 to 100.
    fall: Option<f64>,
    radio: Vec<String>,
}

pub(crate) fn command(args: &[String]) -> Option<Result<(), String>> {
    (args.first()? == "--ride-sound").then(|| match &args[1..] {
        [key, dir, station, seconds, file, rest @ ..] => {
            let mut how = How::default();
            let mut rest = rest.iter();
            while let Some(option) = rest.next() {
                match option.as_str() {
                    "--old-chime" => how.old_chime = true,
                    "--live" => how.live = true,
                    "--rain" => how.rain = true,
                    "--cab" => how.cab = true,
                    "--fall" => how.fall = Some(rest.next().and_then(|s| s.parse().ok()).ok_or("--fall 0~100")?),
                    "--radio" => how.radio = rest.next().ok_or("--radio 말|말")?.split('|').map(Into::into).collect(),
                    "--slow" => {
                        let seconds = rest.next().and_then(|s| s.parse().ok()).filter(|s| (0. ..=1e6).contains(s));
                        crate::audio::speech::slow_down(Duration::from_secs_f64(seconds.ok_or("--slow 초")?));
                    }
                    other => return Err(format!("{other}: 없는 선택")),
                }
            }
            let dir = if dir == "-1" { -1. } else { 1. };
            let seconds = seconds.parse().map_err(|_| "초 형식 오류")?;
            // As in the iOS app, where the main thread only serves its loop.
            std::thread::scope(|s| {
                let ride = s.spawn(|| ride(key, dir, station, seconds, file, &how));
                while !ride.is_finished() {
                    crate::audio::apple::run_loop(0.02);
                }
                ride.join().unwrap_or_else(|_| Err("중단됨".into()))
            })
        }
        _ => Err("--ride-sound 노선 방향(1|-1) 역 초 파일.wav [--old-chime] [--live] [--slow 초] [--rain] [--cab] [--fall 0~100] [--radio 말|말]".into()),
    })
}

fn ride(key: &str, dir: f64, station: &str, seconds: f64, file: &str, how: &How) -> Result<(), String> {
    let json = std::fs::read(crate::data_path("seoul.json")).map_err(|e| e.to_string())?;
    let db = Database::read(&json).map_err(|e| e.to_string())?;
    if !seoul_port::seoul::network::ROUTES
        .iter()
        .any(|r| r.0 == key)
    {
        return Err(format!("{key}: 없는 노선"));
    }
    let start = departure(&db, key, 0, 1., None, None).0;
    let at = start.line.stops.iter().position(|s| s.name == station);
    let at = at.ok_or_else(|| format!("{station}: 없는 역"))?;
    let (plan, tracks) = departure(&db, key, at, dir, None, None);
    let course = Arc::new(Course::new(&plan.line, dir, &tracks));
    let mut sim = Simulation::new(course, Arc::new(plan), Mode::Ride).map_err(|e| e.to_string())?;
    let mut sound = Sound::recording(Speech::new());
    sound.set_old_chime(how.old_chime);
    sound.live = how.live;
    sound.radio = Desk::new(Speech::new());
    let start = Instant::now();
    // Lines due, begun, ended and failed.
    let mut count = [0; 4];
    sound.depart(&sim.plan.line, 0.);
    let hearing = Hearing {
        listener: if how.cab { Listener::Cab } else { Listener::Passenger },
        paused: false,
        volume: 0.74,
        chosen: 0.74,
        rate: 1.,
        car: 0,
        passing: f64::INFINITY,
        after: 0.,
        quiet: false,
    };
    let fall = Fall { weather: if how.rain { Weather::Rain } else { Weather::Clear }, amount: how.fall.unwrap_or(USUAL) };
    sim.set_fall(fall);
    let mut view = View::new(&sim.course, Camera::Passenger, 1.6);
    let mut bridge = 0.;
    let mut caption = Vec::new();
    for tick in 0..(seconds * 60.) as u32 {
        let now = f64::from(tick) / 60.;
        if how.live {
            std::thread::sleep(Duration::from_secs_f64(now).saturating_sub(start.elapsed()));
        }
        sim.step(1. / 60.);
        let events = std::mem::take(&mut sim.events);
        for event in events {
            println!("{now:7.2} {:?}", event.0);
            let occasion = match event.0 {
                Event::Close => Some(Occasion::Close),
                Event::Depart => Some(Occasion::Depart),
                Event::Approach => Some(Occasion::Approach),
                _ => None,
            };
            if let Some(occasion) = occasion {
                let text = bulletin(occasion, &sim.state(), 1.);
                count[0] += [text.ko, text.en].iter().filter(|t| !t.is_empty()).count();
            }
            sound.event(event, &sim, now);
        }
        let course = &sim.course;
        view.eye_distance = sim.position + course.half_train - course.length_of_car * 0.5;
        let place = around(&sim, &view, fall, hearing.volume, None);
        if place.bridge.round() != bridge {
            bridge = place.bridge.round();
            println!("{now:7.2} 다리 {bridge}");
        }
        sound.around(place);
        let said = if now < 3. { &[][..] } else { &how.radio[..] };
        let log = said.iter().enumerate().map(|(i, text)| (i % 2 == 1, &**text));
        sound.radio(log, Reception { level: hearing.volume * 0.7, paused: false, rate: 1. });
        sound.mix(&sim, &hearing, now);
        if sound.caption() != caption {
            caption = sound.caption().to_vec();
            println!("{now:7.2} 자막 {caption:?}");
        }
        for (id, progress) in std::mem::take(&mut sound.news) {
            count[match progress {
                Progress::Working => continue,
                Progress::Start => 1,
                Progress::End => 2,
                Progress::Error => 3,
            }] += 1;
            println!("{now:7.2} 음성 {id} {progress:?}");
        }
        sound.advance(1. / 60.);
    }
    sound.save(file.as_ref())?;
    let [due, begun, ended, failed] = count;
    println!("방송할 줄 {due}, 시작 {begun}, 끝 {ended}, 실패 {failed}");
    println!("Saved {file}");
    Ok(())
}
