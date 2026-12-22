//! Find the shaders which a scene needs but `warm.json` lacks, and add them.
//! No window, no sound, no JavaScript.
//!
//!     node scripts/shader-scenes.mjs > scenes.json
//!     shaders scenes.json src/render/web/warm.json [--check]
//!
//! The scenes are the poses of scripts/parity/poses.json and the drives of
//! motion-drives.mjs. With `--check` the list stays as it is, and the result
//! is an error if something is missing. While the file named by MOTION_HOLD
//! exists no scene begins.
#[allow(dead_code)]
#[path = "../src/host/pose.rs"]
mod pose;

use pose::{Pose, Posed};
use seoul_port::scene::person::Controls;
use seoul_port::seoul::city::set_source_dir;
use seoul_render::{scene::Renderer, warm};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Deserialize)]
struct Scene {
    id: String,
    /// Steps per second and their number. A pose has none.
    #[serde(default)]
    fps: f64,
    #[serde(default)]
    steps: usize,
    #[serde(default)]
    hold: Vec<String>,
    #[serde(default)]
    acts: Vec<Act>,
}
#[derive(Deserialize)]
struct Act {
    step: usize,
    #[serde(rename = "do")]
    what: String,
    #[serde(default)]
    value: i32,
}

const SIZE: [u32; 2] = [480, 270];

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let check = args.iter().position(|a| a == "--check").map(|i| args.remove(i)).is_some();
    let [scenes, list] = &args[..] else { return Err("shaders scenes.json warm.json [--check]".into()) };
    let text = std::fs::read_to_string(scenes).map_err(|e| format!("{scenes}: {e}"))?;
    let scenes: Vec<serde_json::Value> = serde_json::from_str(&text).map_err(|e| format!("{scenes}: {e}"))?;
    let public = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../public");
    set_source_dir(public.to_str().ok_or("public 경로")?);
    let list = Path::new(list);
    let hold = std::env::var_os("MOTION_HOLD").map(PathBuf::from);
    let (mut missing, mut failed) = (0, 0);
    for value in scenes {
        while hold.as_ref().is_some_and(|f| f.exists()) {
            std::thread::sleep(Duration::from_secs(5));
        }
        let scene = Scene::deserialize(&value).map_err(|e| e.to_string())?;
        let pose = Pose::deserialize(&value).map_err(|e| format!("{}: {e}", scene.id))?;
        let mut renderer = Renderer::headless(public.clone())?;
        match play(&scene, &pose, &mut renderer) {
            Ok(skipped) => {
                for what in &skipped {
                    println!("{}: {what}", scene.id);
                }
                failed += usize::from(!skipped.is_empty());
            }
            Err(e) => {
                println!("{}: 그리지 못함 {e}", scene.id);
                failed += 1;
                continue;
            }
        }
        let fresh = warm::missing(&renderer, list)?;
        for e in &fresh {
            println!("{}: {} {} {:?} 파이프라인 {}", scene.id, e.params.kind, e.params.name, e.key, e.states.len());
        }
        missing += fresh.len();
        use std::io::Write;
        std::io::stdout().flush().ok();
        if !check && !fresh.is_empty() {
            warm::add_to(list, fresh)?;
        }
    }
    println!("빠진 셰이더 {missing}, 실패한 장면 {failed}");
    if failed > 0 || check && missing > 0 { Err("목록이 모자라거나 그리지 못한 것이 있습니다.".into()) } else { Ok(()) }
}

/// What could not be drawn as it should.
fn play(scene: &Scene, pose: &Pose, renderer: &mut Renderer) -> Result<Vec<String>, String> {
    let mut posed = Posed::open(pose, f64::from(SIZE[0]) / f64::from(SIZE[1]), renderer)?;
    renderer.settle();
    posed.draw(renderer, SIZE);
    posed.arrange(pose, renderer)?;
    renderer.settle();
    // The monitors in the cab take turns.
    for _ in 0..4 {
        posed.draw(renderer, SIZE);
        posed.refresh(renderer);
    }
    if let Some(then) = &pose.then {
        posed.change(then, renderer)?;
        renderer.settle();
        posed.draw(renderer, SIZE);
    }
    let key = |name: &str| scene.hold.iter().any(|k| k == name);
    let [forward, back, left, right] = ["forward", "back", "left", "right"].map(key);
    let [up, down, fast, crouch] = ["up", "down", "fast", "crouch"].map(key);
    let held = Controls { forward, back, left, right, up, down, fast, crouch };
    for i in 1..=scene.steps {
        for act in scene.acts.iter().filter(|a| a.step == i) {
            let sim = &mut posed.sim;
            match act.what.as_str() {
                "ride" => sim.switch_mode(),
                "door" => sim.use_door(),
                "notch" => sim.set_notch(act.value),
                other => return Err(format!("알 수 없는 조작 {other}")),
            }
        }
        if posed.world.view.flying() {
            posed.world.move_flight(1. / scene.fps, held);
        }
        posed.advance(1. / scene.fps, renderer);
        renderer.settle();
        posed.draw(renderer, SIZE);
    }
    let stats = posed.draw(renderer, SIZE);
    renderer.wait();
    Ok(stats.skipped.into_keys().collect())
}
