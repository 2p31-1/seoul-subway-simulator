//! 출발 화면의 열차 그림(`assets/art/seoul/*.webp`)을 그린다. 장면 없이 열차만 놓고, 어두운
//! 바탕과 밝은 바탕에서 한 번씩 찍어 투명한 정도를 얻는다.
//!
//! ```sh
//! cargo run --release -p seoul-render --example portraits -- <폴더> [이름]...
//! for f in <폴더>/*.png; do cwebp -q 94 "$f" -o native/assets/art/seoul/"$(basename "$f" .png)".webp; done
//! ```
use seoul_port::{
    geom::{Color, Matrix4, v3},
    material::Surfaces,
    model::SceneSink,
    scene::{
        weather::WeatherEffects,
        world::{
            lighting::{Ambient, Lighting, Sun},
            view::{Eye, look_at},
        },
    },
    session::Railway,
    train::{coatings::Canvases, index::{make_train, train_spec}, printing::{RunLabels, printing}},
};
use seoul_render::{frame::Frame, scene::Renderer, tool::save};
use std::path::Path;

/// `catalog::art`가 고르는 이름 모두.
const NAMES: &str = "1 2 3 4 5 6 7 8 9 a b c d e f g h i j k l m n o p \
    2S 2D 9X eX 311047 5111 312014 1G-1 1G-311047 1G-5111 1G-312014";
const SIZE: [usize; 2] = [1100, 430];
/// 가로와 세로로 이만큼 크게 그려 줄인다.
const FINE: usize = 2;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [folder, chosen @ ..] = &args[..] else {
        return Err("portraits <폴더> [이름]...".into());
    };
    std::fs::create_dir_all(folder).map_err(|e| format!("{folder}: {e}"))?;
    let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets"));
    seoul_port::seoul::city::set_source_dir(public.to_str().unwrap());
    let railway = Railway::open()?;
    let kit = Surfaces::open();
    let mut renderer = Renderer::headless(public.to_path_buf())?;
    renderer.begin(&kit);
    let mut empty = None;
    for name in NAMES.split_whitespace().filter(|n| chosen.is_empty() || chosen.iter().any(|c| c == n)) {
        let empty = empty.get_or_insert_with(|| pair(&mut renderer));
        // `1G-`는 광명 셔틀, 세 글자 이상은 1호선의 차량 번호다.
        let (code, vehicle) = match name.strip_prefix("1G-") {
            Some(car) => ("K1G".to_string(), Some(car)),
            None if name.len() > 2 => ("K1".into(), Some(name)),
            None => (format!("K{name}"), None),
        };
        let line = railway.line(&code).or_else(|| railway.line(&code[..2])).ok_or("계통 없음")?;
        let destination = &line.stops.last().ok_or("역 없음")?.name;
        let run = RunLabels { vehicle: vehicle.map(Into::into), ..RunLabels::default() };
        let spec = train_spec(&code, destination, &line.stops, &run);
        let prints = printing(&spec, destination, "", &line.stops, &run, &code);
        let canvases = Canvases { atlas: prints.atlas.clone(), display: prints.display.clone(), route: None };
        let (cars, length) = (spec.count as usize, spec.length);
        let mut train = make_train(&kit, name, &code, spec, &canvases, false);
        train.show(&mut renderer);
        for car in 0..cars {
            let mut place = Matrix4::new();
            place.make_translation(0., 0., length * car as f64);
            train.place(&mut renderer, car, place);
        }
        renderer.settle();
        let drawn = pair(&mut renderer);
        let models: Vec<_> = train.models().collect();
        models.into_iter().for_each(|id| renderer.remove(id));
        let path = Path::new(folder).join(format!("{name}.png"));
        save(&path, SIZE.map(|v| v as u32), &cut_out(empty, &drawn))?;
        println!("{name}");
    }
    Ok(())
}

/// 어두운 바탕과 밝은 바탕.
fn pair(renderer: &mut Renderer) -> [Vec<u8>; 2] {
    [0x000000, 0x909090].map(|backdrop| shoot(renderer, backdrop))
}
fn shoot(renderer: &mut Renderer, backdrop: u32) -> Vec<u8> {
    let hex = |c: u32| *Color::default().set_hex(c.into());
    let position = v3(7., 3.1, -18.4);
    let eye = Eye {
        position,
        rotation: look_at(position, v3(0., 1.93, -5.5)),
        fov: 27.,
        aspect: SIZE[0] as f64 / SIZE[1] as f64,
        near: 0.1,
        far: 260.,
    };
    let lighting = Lighting {
        ambient: Ambient { sky: hex(0xeaf6ff), ground: hex(0xa2acc2), intensity: 2.03 },
        sun: Sun {
            color: hex(0xfff8eb),
            intensity: 2.9,
            position: v3(4., 7., -6.),
            extent: 24.,
            far: 60.,
            ..Sun::default()
        },
        backdrop_color: hex(backdrop),
        backdrop_intensity: 1.,
        exposure: 1.,
        daylight: 1.,
        outside: 1.,
        ..Lighting::default()
    };
    let size = SIZE.map(|v| (v * FINE) as u32);
    let frame = Frame {
        eye: &eye,
        lighting: &lighting,
        weather: &WeatherEffects::default(),
        glass: None,
        seconds: 0.,
        mirror: None,
        feed: None,
        probe: position,
        settings: 0,
        hidden_from_probe: &[],
        size,
        low: false,
        grade: Default::default(),
    };
    renderer.patient(true);
    // 앞 그림에 기대는 효과가 자리를 잡게 한 번 더 그린다.
    for _ in 0..2 {
        let stats = renderer.frame(&frame, size);
        renderer.wait();
        if !stats.skipped.is_empty() {
            println!("  빠진 그리기 {:?}", stats.skipped);
        }
    }
    renderer.pixels()
}

/// 바탕만 찍은 두 장과 열차를 찍은 두 장에서 색과 투명도를 되찾고, 크게 그린 만큼 줄인다.
fn cut_out(empty: &[Vec<u8>; 2], drawn: &[Vec<u8>; 2]) -> Vec<u8> {
    let wide = SIZE[0] * FINE;
    let mut out = Vec::with_capacity(SIZE[0] * SIZE[1] * 4);
    for y in 0..SIZE[1] {
        for x in 0..SIZE[0] {
            // 투명도를 곱한 색과 투명도의 합.
            let mut sum = [0f64; 4];
            for k in 0..FINE * FINE {
                let at = ((y * FINE + k / FINE) * wide + x * FINE + k % FINE) * 4;
                let read = |list: &[Vec<u8>; 2], shot: usize, c: usize| f64::from(list[shot][at + c]);
                let span = |list| (0..3).map(|c| read(list, 1, c) - read(list, 0, c)).sum::<f64>();
                let clear = (span(drawn) / span(empty).max(1.)).clamp(0., 1.);
                for (c, sum) in sum[..3].iter_mut().enumerate() {
                    *sum += (read(drawn, 0, c) - clear * read(empty, 0, c)).max(0.);
                }
                sum[3] += 1. - clear;
            }
            let alpha = sum[3] / (FINE * FINE) as f64;
            // 바탕의 자잘한 흔들림은 지운다.
            if alpha < 0.012 {
                out.extend([0; 4]);
                continue;
            }
            out.extend(sum[..3].iter().map(|v| (v / sum[3]).round().min(255.) as u8));
            out.push((alpha * 255.).round() as u8);
        }
    }
    out
}
