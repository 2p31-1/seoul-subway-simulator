//! 화면 밖에서 도는 필름 시험.
use super::Film;
use crate::{scene::Renderer, upscale::Upscale};

/// 앱이 화면에 없으면 셰이더와 필터가 기다리고, 돌아오면 이어서 끝난다.
#[test]
#[ignore = "GPU가 필요하다"]
fn nothing_is_compiled_or_sent_while_the_gate_is_closed() {
    use crate::warm::{Origin, Warmer, order};
    use std::{sync::mpsc::channel, thread, time::Duration};
    let mut renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let gpu = &mut renderer.gpu;
    let gate = gpu.gate.clone();
    let warmer = Warmer::default();
    let [mut first, _] = order(Origin::Native, false);
    first.truncate(3);
    gate.close();
    warmer.start(&gpu.device, &gate, [first, vec![]]);
    let (send, done) = channel();
    let waits = Duration::from_millis(1500);
    thread::scope(|s| {
        let film = send.clone();
        let (device, shared) = (gpu.device.clone(), gate.clone());
        s.spawn(move || {
            Film::new(&device, &shared, [64, 64], [32, 32], 4, true, false, Upscale::Off, None);
            film.send("film").unwrap();
        });
        s.spawn(move || {
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            gpu.turn(&mut encoder);
            send.send("turn").unwrap();
        });
        let early = done.recv_timeout(waits);
        let left = warmer.left();
        // 실패해도 스레드가 끝나도록 문부터 연다.
        gate.open();
        assert!(early.is_err(), "{early:?}");
        assert!(left > 0);
        for _ in 0..2 {
            done.recv_timeout(Duration::from_secs(60)).unwrap();
        }
    });
    for _ in 0..600 {
        if warmer.left() == 0 {
            return;
        }
        thread::sleep(Duration::from_millis(100));
    }
    panic!("{}개가 남았습니다.", warmer.left());
}

/// 시간 방식은 표본 하나로도 광택을 만들고, 늘린 장면에서 바로 화면 크기로 끝낸다. 끄면 아무것도 남기지 않는다.
#[test]
#[ignore = "GPU가 필요하다"]
fn only_the_temporal_way_gathers_pictures() {
    let renderer = Renderer::headless(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets").into()).unwrap();
    let (device, gate) = (&renderer.gpu.device, &renderer.gpu.gate);
    let mut old: Option<Film> = None;
    for (way, samples) in [(Upscale::Off, 4), (Upscale::Temporal, 1), (Upscale::Spatial, 4), (Upscale::Off, 4)] {
        let film = Film::new(device, gate, [400, 300], [600, 450], samples, true, false, way, old.as_ref());
        assert_eq!((film.gather.is_some(), film.scaler.is_some()), (way == Upscale::Temporal, way == Upscale::Spatial));
        assert_eq!(film.small.is_none(), way == Upscale::Temporal);
        assert!(film.gloss.is_some());
        assert_eq!([film.output.width(), film.output.height()], [600, 450]);
        old = Some(film);
    }
    renderer.wait();
}
