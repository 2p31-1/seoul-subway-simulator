//! 미리 만들 목록의 셰이더를 하나씩 만들며 단계별 시간을 잰다. 첫 설치를 흉내 내려면 새 번들 ID로 감싼다.
//!
//! `warm-cost [스레드 수] [목록.json]`: 변형마다 한 줄씩 풀기, WGSL 읽기, 첫 파이프라인, 나머지
//! 파이프라인(ms). 마지막 줄은 합과 실제로 걸린 시간이다. 환경 변수 `NO_CORNERS`가 있으면 무게중심
//! 좌표가 없는 기기처럼 앱에 든 WGSL을 쓰지 않고 지금 옮긴다.
use seoul_render::{gpu, scene::Renderer, warm};
use std::{
    path::PathBuf,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
    time::Instant,
};

fn main() {
    let renderer = Renderer::headless(PathBuf::from(".")).unwrap();
    let device = &renderer.gpu.device;
    if std::env::var_os("NO_CORNERS").is_some() {
        seoul_render::glsl::SEPARATE.store(false, Relaxed);
    }
    let threads = std::env::args().nth(1).map_or(1, |n| n.parse().unwrap());
    let list = std::env::args().nth(2).map_or_else(|| warm::list(warm::Origin::Native), |p| warm::list_at(p.as_ref()).unwrap());
    let (next, sum) = (AtomicUsize::new(0), Mutex::new([0.; 4]));
    println!("풀기\tWGSL\t첫 것\t나머지\t수\t이름");
    let start = Instant::now();
    let work = || {
        while let Some(e) = list.get(next.fetch_add(1, Relaxed)) {
            let t = cost(device, e);
            sum.lock().unwrap().iter_mut().zip(t).for_each(|(s, v)| *s += v);
            println!("{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}\t{} {} {}", t[0], t[1], t[2], t[3], e.states.len(), e.params.kind, e.params.name, e.key);
        }
    };
    std::thread::scope(|s| (0..threads).for_each(|_| drop(s.spawn(work))));
    let (sum, count) = (sum.into_inner().unwrap(), list.iter().map(|e| e.states.len()).sum::<usize>());
    let took = start.elapsed().as_secs_f64() * 1e3;
    println!("{:.0}\t{:.0}\t{:.0}\t{:.0}\t{count}\t합, 셰이더 {}, 걸린 시간 {took:.0} ms", sum[0], sum[1], sum[2], sum[3], list.len());
}

fn cost(device: &wgpu::Device, e: &warm::Entry) -> [f64; 4] {
    let mut at = Instant::now();
    let mut lap = || std::mem::replace(&mut at, Instant::now()).elapsed().as_secs_f64() * 1e3;
    let program = warm::program(e).unwrap();
    let mut t = [lap(), 0., 0., 0.];
    let shader = gpu::Shader::new(device, &e.key, program);
    t[1] = lap();
    for (k, state) in e.states.iter().enumerate() {
        drop(gpu::build(device, &Default::default(), &shader, state));
        t[2 + k.min(1)] += lap();
    }
    t
}
