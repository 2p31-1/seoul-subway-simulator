//! Words and captions of the announcements.
use crate::{DB, board, runs, start, until};
use rayon::prelude::*;
use seoul_port::seoul::announcement::{Language, Order, Progress, StationPa, Voice};
use seoul_port::seoul::announcement_scripts::{Bulletin, Occasion, bulletin};
use seoul_port::seoul::service::{Booking, Run, Runs, departures};
use seoul_port::simulation::{EventName, Mode, Simulation};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The whole trip of a run in the timetable.
fn booked(run: &Run, runs: &Runs, day: f64) -> Simulation {
    let index = run.calls[0].station as usize;
    let all: Vec<Booking> = departures(runs, &run.key, index, run.dir, day);
    let ticket = all.iter().find(|b| b.run.number == run.number && b.at == 0).unwrap();
    board(&run.key, index, run.dir, Some(ticket), Mode::Ride)
}
fn end(mut s: Simulation) -> Bulletin {
    s.target = s.last;
    s.current = s.last - 1;
    bulletin(Occasion::Approach, &s.state(), 1.)
}

#[test]
fn trains_that_leave_the_circle_say_that_it_is_the_last_stop() {
    let stops = &DB.route("K2").stops;
    for (day, laps) in [(0., 31), (1., 22)] {
        let day_runs = runs("K2", day);
        let mut seen = BTreeMap::new();
        let mut chosen = vec![];
        for run in day_runs.iter().filter(|r| r.key == "K2") {
            let name = stops[run.calls.last().unwrap().station as usize].name.as_str();
            // Of the other stations a few tell enough.
            if name != "성수" && *seen.entry(name).or_insert(0) >= 2 {
                continue;
            }
            *seen.entry(name).or_insert(0) += 1;
            chosen.push((name, run));
        }
        let told = |&(_, run): &(&'static str, &Arc<Run>)| {
            let trip = booked(run, &day_runs, day);
            // One that begins at Sindorim and ends there after a lap takes over
            // another run at Seongsu.
            let name = trip.course.stations[trip.last].stop.name.clone();
            let round = trip.goes_round();
            let said = end(trip);
            let last = said.ko.contains("종착역인");
            assert_eq!(last, said.ko.contains("안녕히 가십시오"), "{}", said.ko);
            assert_eq!(last, said.en.contains("last station"), "{}", said.en);
            assert_eq!(last, !round, "{} {name}: {}", run.number, said.ko);
            if name == "신도림" {
                assert!(said.ko.contains("까치산행 열차로 갈아타시기 바랍니다"), "{}", said.ko);
            }
            name == "성수" && last
        };
        let ends = chosen.par_iter().filter(|c| told(c)).count();
        println!("day {day}: {seen:?}, {ends} end at Seongsu");
        assert_eq!(ends, laps);
    }
    // Without a timetable the train goes round for ever.
    assert!(!end(start("K2", 1., Some("성수"), Mode::Ride)).ko.contains("종착역"));
}

#[test]
fn gimpo_names_only_what_lies_ahead() {
    let depart = |origin, dir| bulletin(Occasion::Depart, &start("Km", dir, Some(origin), Mode::Ride).state(), 1.).ko;
    assert!(depart("양촌", 1.).contains("열차는 김포한강신도시, 사우, 고촌을 경유하는 김포공항"), "{}", depart("양촌", 1.));
    assert!(depart("김포공항", -1.).contains("열차는 고촌, 사우(김포시청), 김포한강신도시를 경유하는 양촌"));
    assert!(depart("걸포북변", 1.).contains("열차는 사우, 고촌을 경유하는 "));
    assert!(depart("풍무", 1.).contains("열차는 고촌을 경유하는 "));
    assert!(depart("사우", -1.).contains("열차는 김포한강신도시를 경유하는 "));
    assert!(!depart("고촌", 1.).contains("경유"));
    assert!(!depart("구래", -1.).contains("경유"));
}

#[test]
fn particles_and_the_platforms_of_seoul_station_are_right() {
    let approach = |key: &str, before: &str, dir| bulletin(Occasion::Approach, &start(key, dir, Some(before), Mode::Ride).state(), 1.).ko;
    let hoeryong = approach("K1", "의정부", 1.);
    assert!(hoeryong.contains("의정부경전철로 "), "{hoeryong}");
    let line = runs("K1S", 0.);
    let express = line.iter().find(|r| r.type_ == "서울 급행" && r.dir == -1.).unwrap();
    let said = end(booked(express, &line, 0.)).ko;
    assert!(said.contains("서울역, 서울역입니다") && !said.contains("지하"), "{said}");
    let below = approach("K1", "남영", -1.);
    assert!(below.contains("서울역, 지하 서울역"), "{below}");
    // Only on the trains of KORAIL.
    let metro = line.iter().find(|r| r.number.starts_with('S') && r.key == "K1" && r.dir == -1. && r.calls[0].station > 40.).unwrap();
    let mut s = booked(metro, &line, 0.);
    s.target = s.course.stations.iter().position(|p| p.stop.name == "서울역").unwrap();
    let said = bulletin(Occasion::Approach, &s.state(), 1.).ko;
    assert!(said.contains("서울역, 서울역") && !said.contains("지하 서울역"), "{said}");
}

#[test]
fn transfers_are_told_as_each_operator_does() {
    let approach = |key: &str, before: &str, dir| bulletin(Occasion::Approach, &start(key, dir, Some(before), Mode::Ride).state(), 1.);
    let both = |key: &str, name: &str, words: &str| {
        // Whichever way leads there: the names of the directions are the same.
        let at = DB.route(key).stops.iter().position(|s| s.name == name).unwrap();
        let before = &DB.route(key).stops[at - 1].name;
        let said = approach(key, before, 1.).ko;
        assert!(said.contains(words), "{key} {name}: {said}");
    };
    both("K6", "연신내", "대화, 오금 방면은 3호선으로 갈아타시기 바라며, GTX-A 열차를");
    both("K5", "까치산", "계속해서 양천구청, 신도림 방면으로 가실 손님은");
    both("K3", "옥수", "한강버스, 경의중앙선 열차를 이용하실 수 있는 옥수");
    both("Kb", "주안", "서울이나 인천 방면으로 가실 승객은 이번 역에서 1호선으로");
    both("Kn", "대방", "방면으로 가실 손님은 이번 역에서 1호선 열차로");
    // Ordinary trains call there as well as the KTX.
    let yongsan = approach("K1", "남영", 1.).ko;
    assert!(yongsan.contains("KTX와 일반열차를 이용하실 고객께서는"), "{yongsan}");
    let guro = approach("K1", "신도림", 1.).ko;
    assert!(guro.contains("서동탄, ") && guro.matches("서동탄").count() == 1, "{guro}");
}

/// Some stations tell those for the other branch to change there already.
#[test]
fn it_is_said_where_changing_is_easier() {
    let told = |group: &str, name: &str, wanted: &dyn Fn(&Run, &str) -> bool| {
        let line = runs(group, 0.);
        // Those of other routes are cut where these part.
        let run = line.iter().filter(|r| r.key == group).find(|r| {
            let stop = |at: f64| DB.route(&r.key).stops[at as usize].name.as_str();
            let calls: Vec<&str> = r.calls.iter().map(|c| stop(c.station)).collect();
            // It comes from further away and calls at the station and the next.
            calls.iter().position(|c| *c == name).is_some_and(|at| at > 0) && wanted(r, calls.last().unwrap())
        });
        let run = run.unwrap_or_else(|| panic!("no train at {name}"));
        let mut s = booked(run, &line, 0.);
        s.target = s.course.stations.iter().position(|p| p.stop.name == name).unwrap();
        s.current = s.target - 1;
        let said = bulletin(Occasion::Approach, &s.state(), 1.);
        println!("{} {}: {} / {}", run.key, run.number, said.ko, said.en);
        said
    };
    let metro = |r: &Run| r.number.starts_with('S');
    let words = "열차를 갈아타시면 편리합니다";
    let west = told("K1", "신도림", &|r, last| metro(r) && last == "인천");
    assert!(west.ko.contains("2호선으로 갈아타시고, 광명, 천안 방면으로") && west.ko.ends_with("우리 열차는 인천, 인천행 열차입니다."));
    assert!(west.en.contains("or for Cheonan."));
    let west = told("K1", "신도림", &|r, last| !metro(r) && r.type_ == "일반" && last == "인천");
    assert!(!west.ko.contains(words));
    let south = told("K1S", "신도림", &|r, last| !metro(r) && r.type_ == "일반" && last == "신창");
    assert!(south.ko.contains("인천 방면으로 가실 고객께서도") && south.ko.contains("다음역인 구로역에서"));
    let north = told("K1", "석계", &|r, last| metro(r) && r.dir == -1. && last == "광운대");
    assert!(north.ko.contains("의정부, 소요산 방면으로 가실 고객께서도") && north.ko.contains("다음 정차역인 광운대역"));
    let east = told("Kc", "양정", &|_, last| last == "덕소");
    assert!(east.ko.contains("용문 방면으로 가실 고객께서도") && east.ko.contains("다음역인 덕소역에서"));
    let east = told("Kc", "양정", &|r, last| r.dir == 1. && last == "용문");
    assert!(!east.ko.contains(words));
}

#[test]
fn the_ends_of_lines_have_their_own_words() {
    let last = |key: &str, dir| end(start(key, dir, None, Mode::Ride));
    let airport = [1., -1.].map(|dir| last("Ke", dir)).into_iter().find(|b| b.ko.contains("서울, 서울역")).unwrap();
    assert!(airport.ko.contains("지하 3층 환승통로") && airport.ko.ends_with("안녕히 가십시오."), "{}", airport.ko);
    assert!(airport.en.contains("third basement floor") && !airport.en.contains("You can transfer to"), "{}", airport.en);
    let shuttle = [1., -1.].map(|dir| last("K2S", dir));
    let seongsu = shuttle.iter().find(|b| b.ko.contains("성수")).unwrap();
    assert!(seongsu.ko.contains("성수, 성수역") && !seongsu.ko.contains("무신사"), "{}", seongsu.ko);
}

fn voices(tags: &[&str]) -> Vec<Voice> {
    let voice = |tag: &&str| Voice { id: tag.to_string(), name: tag.to_string(), lang: tag.to_string(), local: true, default: false };
    tags.iter().map(voice).collect()
}
/// What is said and written until nothing more comes. Every line lasts 20 s,
/// and Korean ones fail if `mute`.
fn play(occasion: Occasion, s: &Simulation, tags: &[&str], mute: bool) -> (Vec<String>, Vec<String>) {
    let mut pa = StationPa::default();
    pa.natural = true;
    pa.set_voices(voices(tags), 0.);
    pa.set_captions(Some(true), 0.);
    pa.say(occasion, &s.state(), 1., 1., 0.);
    let (mut said, mut written, mut ends) = (vec![], vec![], vec![]);
    for i in 0..1200 {
        let now = f64::from(i) * 0.1;
        for order in pa.orders() {
            match order {
                Order::Speak(line) => {
                    if mute && line.language == Language::Korean {
                        pa.progress(line.id, Progress::Error, now);
                    } else {
                        pa.progress(line.id, Progress::Start, now);
                        ends.push((now + 20., line.id));
                        said.push(line.text);
                    }
                }
                Order::Caption(all) => written.extend(all.into_iter().map(|c| c.1)),
                _ => (),
            }
        }
        while let Some(at) = ends.iter().position(|(end, _)| now >= *end) {
            pa.progress(ends.remove(at).1, Progress::End, now);
        }
        pa.advance(now);
    }
    (said, written)
}

#[test]
fn only_the_doors_are_announced_in_english_when_korean_fails() {
    let s = start("Ko", 1., None, Mode::Ride);
    let english = |occasion, tags: &[&str], mute| {
        let (said, _) = play(occasion, &s, tags, mute);
        said.iter().any(|x| x.contains("Doors closing"))
    };
    assert!(bulletin(Occasion::Depart, &s.state(), 1.).en.is_empty());
    assert!(english(Occasion::Close, &["en-US"], false));
    assert!(english(Occasion::Close, &["ko-KR", "en-US"], true));
    assert!(!english(Occasion::Depart, &["en-US"], false));
    assert!(!english(Occasion::Depart, &["ko-KR", "en-US"], true));
}

#[test]
fn captions_write_station_numbers_as_on_the_signs() {
    let s = start("K1", -1., Some("남영"), Mode::Ride);
    let (said, written) = play(Occasion::Approach, &s, &["ko-KR", "en-US"], false);
    let (said, written) = (said.join(" "), written.join(" "));
    assert!(said.contains("station number is 1 3 3."), "{said}");
    assert!(written.contains("station number is 133."), "{written}");
    assert!(said.contains("K T X") && written.contains("KTX") && !written.contains("K T X"), "{written}");
}

#[test]
fn the_next_stop_is_announced_again_after_a_derailment() {
    let mut s = start("K4", 1., None, Mode::Ride);
    let called = |s: &Simulation| s.events.iter().filter(|e| e.0 == EventName::Approach).count();
    until(&mut s, |s| called(s) == 1);
    s.events.clear();
    let mut back = s.clone();
    back.announce_again();
    for train in [&mut s, &mut back] {
        train.step(0.1);
    }
    assert_eq!((called(&s), called(&back)), (0, 1));
}
