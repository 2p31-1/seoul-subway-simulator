//! Put the ported prints and displays of the player's train in place of
//! those of a web scene, and write `<pose>.cab.scn` for the packet renderer:
//!
//! ```sh
//! node scripts/port/scene-base.mjs cab-k3-oksu <dir>
//! cargo run --release -p seoul-port --features oracle --example cab-swap -- <dir>/cab-k3-oksu
//! seoul-metal --headless --mute --scene <dir>/cab-k3-oksu.cab.scn --capture cab.png
//! ```
//!
//! It starts from `<pose>.train.scn` of `train-swap` when there is one, so
//! that the shapes are the ported ones as well.
use seoul_port::canvas::{Bitmap, Picture};
use seoul_port::geom::Matrix4;
use seoul_port::material::{Mat, Surfaces};
use seoul_port::model::*;
use seoul_port::oracle::{Value, course, line, read};
use seoul_port::scn::Packet;
use seoul_port::seoul::brake_blend::{BrakeBlend, CarBrake};
use seoul_port::seoul::changeover::ChangeoverState;
use seoul_port::seoul::dispatch::{CabDisplay, DisplayCall, Neighbour};
use seoul_port::seoul::service::Run as Booked;
use seoul_port::texture::Image;
use seoul_port::train::player::{PlayerTrain, Run};
use seoul_port::train::printing::PrintState;
use seoul_canvas::replay::{Pictures, Replay};
use serde_json::Value as J;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// The writes to textures, for the other calls do not matter here.
#[derive(Default)]
struct Stage {
    models: u64,
    writes: Vec<(u64, [u32; 4], Vec<u8>)>,
}
impl SceneSink for Stage {
    fn insert(&mut self, _: Model) -> ModelId {
        self.models += 1;
        ModelId(self.models)
    }
    fn remove(&mut self, _: ModelId) {}
    fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
    fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn set_draw_shadow(&mut self, _: ModelId, _: usize, _: bool, _: bool) {}
    fn write_instances(&mut self, _: ModelId, _: usize, _: usize, _: &[Instance]) {}
    fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
    fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
    fn write_texture(&mut self, id: u64, rect: [u32; 4], pixels: &[u8]) {
        self.writes.push((id, rect, pixels.into()))
    }
}
impl Stage {
    /// What the texture of a material shows after all the writes.
    fn picture(&self, kit: &Surfaces, key: Mat) -> Bitmap {
        let texture = kit.material(key).map.clone().unwrap();
        let Image::Canvas(first) = &texture.image else { panic!("not a canvas") };
        let mut out = Bitmap { width: first.width, height: first.height, pixels: first.pixels().unwrap().to_vec() };
        for (_, [x, y, w, h], pixels) in self.writes.iter().filter(|w| w.0 == texture.id) {
            let [x, y, w, h] = [x, y, w, h].map(|n| *n as usize);
            for row in 0..h {
                let at = ((y + row) * out.width + x) * 4;
                out.pixels[at..at + w * 4].copy_from_slice(&pixels[row * w * 4..(row + 1) * w * 4]);
            }
        }
        out
    }
}
fn word(v: &Value) -> Option<String> {
    v.some().map(|v| v.text().into())
}
fn names(v: &Value) -> Vec<String> {
    v.list().iter().map(|s| s.text().into()).collect()
}
fn display(v: &Value) -> Option<CabDisplay> {
    let v = v.some()?;
    let time = |c: &Value, k: &str| c[k].some().map_or(0., Value::num);
    let other = |o: &Value| Neighbour {
        run: Arc::new(Booked {
            number: o["number"].text().into(),
            type_: String::new(),
            key: String::new(),
            dir: o["dir"].num(),
            calls: vec![],
        }),
        position: o["position"].num(),
        stopped: o["stopped"].bool(),
    };
    let call = |c: &Value| DisplayCall { name: c["name"].text().into(), arrival: time(c, "arrival"), departure: time(c, "departure") };
    Some(CabDisplay {
        stations: names(&v["stations"]),
        position: v["position"].num(),
        dir: v["dir"].num(),
        others: v["others"].list().iter().map(other).collect(),
        calls: v["calls"].list().iter().map(call).collect(),
        number: v["number"].text().into(),
        now: v["now"].num(),
        ato: v["ato"].bool(),
        call_index: v["callIndex"].some().map(Value::num).filter(|i| *i >= 0.).map(|i| i as usize),
        itinerary: names(&v["itinerary"]),
        marker_dir: v["markerDir"].num(),
        stopped: v["stopped"].bool(),
        delay_seconds: v["delaySeconds"].some().map(Value::num),
    })
}

/// The web drawings use no pictures of others.
struct Alone;
impl Pictures for Alone {
    fn image(&self, _: u64) -> Option<Picture> {
        None
    }
    fn canvas(&self, _: u64) -> Option<Picture> {
        None
    }
    fn pixels(&self, _: &J) -> Option<Vec<u8>> {
        None
    }
}
/// Draw the commands of the web with the same crate and compare.
fn compare(name: &str, web: &J, ours: &Bitmap) {
    let mut replay = Replay::new(ours.width, ours.height, web["opaque"] == true);
    replay.run(web["ops"].as_array().unwrap(), &Alone).unwrap();
    let theirs = replay.context.read(0, 0, ours.width, ours.height);
    let (mut count, mut most, mut places) = (0, 0, HashMap::new());
    for (i, (a, b)) in theirs.chunks_exact(4).zip(ours.pixels.chunks_exact(4)).enumerate() {
        let off = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
        if off > 0 {
            count += 1;
            most = most.max(off);
            *places.entry((i % ours.width / 64 * 64, i / ours.width / 64 * 64)).or_insert(0) += 1;
        }
    }
    let mut places: Vec<_> = places.into_iter().collect();
    places.sort_by_key(|p| std::cmp::Reverse(p.1));
    places.truncate(6);
    println!("{name}: {}x{}, {count} pixels differ by up to {most}, most of them around {places:?}", ours.width, ours.height);
}

fn main() {
    let base = std::env::args().nth(1).expect("path of the pose without its extension");
    let swapped = std::fs::read(format!("{base}.train.scn"));
    let mut packet = Packet::read(&swapped.unwrap_or_else(|_| std::fs::read(format!("{base}.scn")).unwrap()));
    let input = read(&mut std::fs::read(format!("{base}.port")).unwrap().as_slice());
    let (course, ride) = (course(&input), &input["ride"]);
    let own = &course.line;
    let stop = |v: &Value| own.stops.iter().find(|s| s.name == v["name"].text() && s.d == v["d"].num()).unwrap().clone();
    let run = Run {
        destination: ride["destination"].text().into(),
        number: word(&ride["number"]),
        type_: word(&ride["type"]),
        calls: ride["calls"].list().iter().map(stop).collect(),
        network: Some(Arc::new(input["net"].list().iter().map(|l| Arc::new(line(l))).collect())),
        clock: Some(ride["clock"].num()),
    };
    let (kit, mut stage) = (Surfaces::default(), Stage::default());
    let mut player = PlayerTrain::new(&kit, "swap", own, &run);
    player.show(&kit, &mut stage);
    player.open_car(&kit, &mut stage, ride["car"].num());
    let display = display(&ride["display"]);
    let brakes = ride["brakes"].some().map(|v| {
        let mut b = BrakeBlend::new(&own.train);
        (b.cut_out, b.compressor) = (v["cutOut"].bool(), v["compressor"].bool());
        (b.regen, b.air) = (v["regen"].num(), v["air"].num());
        let car = |c: &Value| CarBrake { motor: c["motor"].bool(), bc: c["bc"].num(), mr: c["mr"].num(), regen: c["regen"].num() };
        b.cars = v["cars"].list().iter().map(car).collect();
        b
    });
    let changeover = ride["changeover"].some().map(|_| {
        let (at, last) = (ride["position"].num(), ride["destination"].text());
        let last = course.stations.iter().rfind(|s| s.stop.name == last).unwrap().d;
        ChangeoverState::new(&course, at, last, ride["ride"].bool())
    });
    let (s, n) = (&ride["state"], |k: &str| ride["state"][k].num());
    let state = PrintState {
        speed: n("speed"),
        notch: n("notch"),
        left: n("left"),
        right: n("right"),
        next: s["next"].text(),
        at_station: s["atStation"].bool(),
        line_speed: n("limit"),
        time: n("time"),
        door_side: n("side"),
        remaining: n("remaining"),
        clock: Some(ride["clock"].num()),
        display: display.as_ref(),
        changeover: changeover.as_ref(),
        brakes: brakes.as_ref(),
    };
    // The pages of the displays turn with the time since the station changed,
    // which scene-base.mjs makes the present by the same two calls.
    for next in ["", state.next] {
        player.update(&kit, &mut stage, &PrintState { next, ..state });
        player.settle(&mut stage);
    }

    let json = packet.json().clone();
    let index = |kind: &str| -> HashMap<u64, J> {
        json[kind].as_array().unwrap().iter().map(|r| (r["id"].as_u64().unwrap(), r.clone())).collect()
    };
    let (materials, textures, images) = (index("material"), index("texture"), index("image"));
    let web = input["trains"].list().iter().find(|t| t["own"].bool()).expect("the player's train is not in the scene");
    let objects: HashSet<u64> = web["objects"].nums().into_iter().map(|v| v as u64).collect();
    let image = |m: &J| textures[&m["maps"]["map"].as_u64().unwrap()]["image"].as_u64().unwrap();
    let keys = player.train.coatings.keys;
    let (mut atlas, mut screen) = (None, None);
    for d in json["draw"].as_array().unwrap().iter().filter(|d| objects.contains(&d["object"].as_u64().unwrap())) {
        let m = &materials[&d["material"].as_u64().unwrap()];
        match m["key"].as_str() {
            Some("rail-v3-atlas") => atlas = Some(image(m)),
            Some("rail-v3-screen") => screen = Some(image(m)),
            _ => {}
        }
    }
    let route = images.values().find(|i| i["kind"] == "canvas" && i["width"] == 1200 && i["height"] == 594).map(|i| i["id"].as_u64().unwrap());
    let route_key = player.train.coatings.route.filter(|_| player.train.selected == Some(0));
    for (name, id, key) in [("atlas", atlas, Some(keys[2])), ("screen", screen, Some(keys[3])), ("route", route, route_key.map(|r| r[0]))] {
        let (Some(id), Some(key)) = (id, key) else {
            println!("{name}: web {}, port {}", id.is_some(), key.is_some());
            continue;
        };
        let picture = stage.picture(&kit, key);
        let size = [picture.width, picture.height];
        assert!(images[&id]["width"] == size[0] && images[&id]["height"] == size[1], "{name}: {size:?}, web {}", images[&id]);
        compare(name, &images[&id], &picture);
        packet.paint(id, &picture.pixels);
    }
    std::fs::write(format!("{base}.cab.scn"), packet.write()).unwrap();
}
