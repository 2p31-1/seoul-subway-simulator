//! `--ride-sound <line> <1|-1> <station> <seconds> <file.wav> [--old-chime]`
//! rides with
//! the ported simulation and writes everything that is heard, the voices of
//! this Mac included. No device is opened and no web code runs.
use super::*;
use seoul_port::{
    audio::Listener,
    course::Course,
    seoul::network::{Database, departure},
    simulation::Mode,
};

pub(crate) fn command(args: &[String]) -> Option<Result<(), String>> {
    (args.first()? == "--ride-sound").then(|| match &args[1..] {
        [key, dir, station, seconds, file, rest @ ..] if rest.iter().all(|a| a == "--old-chime") => {
            let old = !rest.is_empty();
            let dir = if dir == "-1" { -1. } else { 1. };
            let seconds = seconds.parse().map_err(|_| "초 형식 오류")?;
            // As in the iOS app, where the main thread only serves its loop.
            std::thread::scope(|s| {
                let ride = s.spawn(|| ride(key, dir, station, seconds, file, old));
                while !ride.is_finished() {
                    crate::audio::apple::run_loop(0.02);
                }
                ride.join().unwrap_or_else(|_| Err("중단됨".into()))
            })
        }
        _ => Err("--ride-sound 노선 방향(1|-1) 역 초 파일.wav [--old-chime]".into()),
    })
}

fn ride(key: &str, dir: f64, station: &str, seconds: f64, file: &str, old_chime: bool) -> Result<(), String> {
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
    sound.set_old_chime(old_chime);
    sound.depart(&sim.plan.line, 0.);
    let hearing = Hearing {
        listener: Listener::Passenger,
        paused: false,
        volume: 0.74,
        rate: 1.,
        car: 0,
        passing: f64::INFINITY,
        after: 0.,
        quiet: false,
    };
    let mut caption = Vec::new();
    for tick in 0..(seconds * 60.) as u32 {
        let now = f64::from(tick) / 60.;
        sim.step(1. / 60.);
        let events = std::mem::take(&mut sim.events);
        for event in events {
            println!("{now:7.2} {:?}", event.0);
            sound.event(event, &sim, now);
        }
        sound.mix(&sim, &hearing, now);
        if sound.caption() != caption {
            caption = sound.caption().to_vec();
            println!("{now:7.2} 자막 {caption:?}");
        }
        for (id, progress) in std::mem::take(&mut sound.news) {
            println!("{now:7.2} 음성 {id} {progress:?}");
        }
        sound.advance(1. / 60.);
    }
    sound.save(file.as_ref())?;
    println!("Saved {file}");
    Ok(())
}
