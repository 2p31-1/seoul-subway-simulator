//! Bake whole station names in the Seoul Namsan and Korail signage faces.
//!
//! The faces are licensed for local use only, so the app must never carry
//! them. The build machine's installed copies are read here and only the
//! finished lettering of each station name actually signed in a face is
//! kept: merged ink spans of the complete name (or, for the Korail LED
//! boards, the dot cells of the complete destination). No font file,
//! outline, glyph table or per-character entry reaches OUT_DIR, and the
//! names come only from the exported route data, never from free text.
use super::bake;
use super::rules::{self, Style};
use ab_glyph::FontVec;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

/// Scene-specific Seoul Namsan `inscription` lettering of station names
/// (glyph size rules::INSCRIPTION): (route keys, stop code, the stops whose
/// names its signs carry). Every code must be a stop of those routes; the
/// station_art_tests coverage test fails on any name drawn but not listed.
const SCENES: &[(&[&str], &str, &[&str])] = &[
    // yeouinaru.rs: the name wrapped round the platform columns.
    (&["K5"], "527", &["527"]),
    // k12_yongsan.rs: 노량진's two-line board.
    (&["K1", "K1S", "K1D"], "136", &["136"]),
    // k12_suwon.rs and k12_cheonan.rs: Line 1 south nameboards, with the
    // neighbouring stops on the Cheonan-Asan section.
    (&["K1S", "K1D"], "P151", &["P151"]),
    (&["K1S", "K1D"], "P155", &["P155"]),
    (&["K1S", "K1D"], "P156", &["P156"]),
    (&["K1D"], "P157-1", &["P157-1"]),
    (&["K1S"], "P158", &["P158"]),
    (&["K1S"], "P159", &["P159"]),
    (&["K1S"], "P161", &["P161"]),
    (&["K1S"], "P163", &["P163"]),
    (&["K1S"], "P164", &["P164"]),
    (&["K1S"], "P167", &["P166", "P167", "P168"]),
    (&["K1S"], "P168", &["P167", "P168", "P169"]),
    (&["K1S"], "P170", &["P169", "P170", "P171"]),
    (&["K1S"], "P171", &["P170", "P171", "P172"]),
    (&["K1S"], "P174", &["P173", "P174", "P176"]),
    (&["K1S"], "P176", &["P176"]),
    // seongsu.rs: 한양대 direction boards and 성수's own.
    (&["K2"], "209", &["208", "209", "210"]),
    (&["K2", "K2S"], "211", &["211"]),
    // suseo.rs (SRT) and airport_t1.rs (AREX Terminal 1 → 2 board).
    (&["KoS"], "X108", &["X108"]),
    (&["Ke"], "A10", &["A10", "A11"]),
];

const DISABLE: &str = "SEOUL_METAL_STATION_ART";

type Request = (Style, u16, String);

fn size_key(size: f32) -> u16 {
    (size * 4.) as u16
}

fn face(style: Style) -> Option<(FontVec, PathBuf)> {
    if env::var(DISABLE).is_ok_and(|v| v == "0") {
        return None;
    }
    let dirs = env::home_dir()
        .map(|home| home.join("Library/Fonts"))
        .into_iter()
        .chain([PathBuf::from("/Library/Fonts")]);
    for dir in dirs {
        for file in style.files() {
            let path = dir.join(file);
            if let Ok(data) = fs::read(&path)
                && let Ok(face) = FontVec::try_from_vec(data)
            {
                return Some((face, path));
            }
        }
    }
    None
}

fn stop_names(db: &Value, line: &str) -> Vec<(String, String)> {
    db[line]["stops"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| {
            (
                s[0].as_str().unwrap().to_owned(),
                s[1].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// Every (style, size, name) the scenery signs, from the exported routes.
fn requests(out: &Path) -> (BTreeSet<Request>, BTreeSet<String>) {
    let routes: Vec<Value> =
        serde_json::from_slice(&fs::read(out.join("routes.json")).unwrap()).unwrap();
    let tracks = fs::read(out.join("tracks.bin")).unwrap();
    let db: Value =
        serde_json::from_str(&fs::read_to_string("../../public/data/seoul.json").unwrap()).unwrap();
    let mut names = BTreeSet::new();
    let mut leds = BTreeSet::new();
    let mut add = |style, size, name: &str| {
        names.insert((style, size_key(size), name.to_owned()));
    };
    for route in &routes {
        let key = route["key"].as_str().unwrap();
        let offset = route["offset"].as_f64().unwrap() as usize;
        let count = route["count"].as_f64().unwrap() as usize;
        // Sample row i is at chainage 4i − 240; column 9 flags tunnel.
        let tunnel = |i: usize| {
            let at = offset + i.min(count - 1) * 48 + 36;
            f32::from_le_bytes(tracks[at..at + 4].try_into().unwrap()) > 0.5
        };
        let stops = route["stops"].as_array().unwrap();
        for stop in stops {
            let (name, code) = (
                stop["name"].as_str().unwrap(),
                stop["code"].as_str().unwrap(),
            );
            let d = stop["d"].as_f64().unwrap() as f32;
            let half = stop["length"].as_f64().unwrap() as f32 * 0.5 + 8.;
            let row = |d: f32| ((d + 240.) * 0.25).max(0.) as usize;
            let states: BTreeSet<bool> = (row(d - half)..=row(d + half)).map(tunnel).collect();
            for tunnel in states {
                if rules::korail_plates(key, code, tunnel) {
                    // korail_signs::board: this stop and its neighbours.
                    for path in rules::plate_paths(key, code) {
                        let list = stop_names(&db, path);
                        let Some(i) = list.iter().position(|(c, _)| c == code) else {
                            continue;
                        };
                        add(Style::Korail, rules::PLATE_MAIN, &list[i].1);
                        for j in [i.wrapping_sub(1), i + 1] {
                            if let Some((_, near)) = list.get(j) {
                                add(Style::Korail, rules::PLATE_SMALL, near);
                            }
                        }
                    }
                } else if let Some(style) = rules::station_style(key, tunnel) {
                    add(style, rules::NAMEPLATE, name);
                }
            }
        }
        // korail_led::running: the destination of the Line 1 services.
        if matches!(key, "K1" | "K1S" | "K1D" | "K1G")
            && let Some(end) = stops.iter().rfind(|s| s["serve"].as_bool() == Some(true))
        {
            leds.insert(end["name"].as_str().unwrap().to_owned());
        }
    }
    for &(keys, code, signed) in SCENES {
        for &key in keys {
            let stops: Vec<_> = routes
                .iter()
                .filter(|r| r["key"] == key)
                .flat_map(|r| r["stops"].as_array().unwrap())
                .collect();
            let name = |code: &str| {
                let stop = stops.iter().find(|s| s["code"] == code);
                stop.unwrap_or_else(|| panic!("{key} {code} is not a stop in the route data"))
                    ["name"]
                    .as_str()
                    .unwrap()
            };
            name(code);
            for &code in signed {
                add(Style::Seoul, rules::INSCRIPTION, name(code));
            }
        }
    }
    (names, leds)
}

pub fn bake(out: &Path) {
    println!("cargo:rerun-if-env-changed={DISABLE}");
    println!("cargo:rerun-if-changed=build/station_art.rs");
    println!("cargo:rerun-if-changed=src/fonts/bake.rs");
    println!("cargo:rerun-if-changed=src/fonts/rules.rs");
    let (requests, leds) = requests(out);
    let mut faces = BTreeMap::new();
    for style in Style::ALL {
        match face(style) {
            Some((face, path)) => {
                // Rebake when the local face is replaced, not on every build.
                println!("cargo:rerun-if-changed={}", path.display());
                faces.insert(style, face);
            }
            None => println!(
                "cargo:warning={style:?} station face not installed: those names use the run-time fallback"
            ),
        }
    }
    let mut spans = Vec::new();
    let mut table = String::from("static LABELS: &[(u8, u16, &str, u16, u16, u32, u32)] = &[\n");
    let mut wanted = String::from("#[cfg(test)]\nstatic REQUESTED: &[(u8, u16, &str)] = &[\n");
    for (style, size, name) in &requests {
        writeln!(wanted, "    ({}, {size}, {name:?}),", *style as u8).unwrap();
        let Some(face) = faces.get(style) else {
            continue;
        };
        // A face missing any syllable leaves the name to run-time fallback,
        // exactly as `lettering` would switch to the system face.
        if !bake::covers(face, name) {
            println!("cargo:warning={style:?} face lacks a syllable of {name}");
            continue;
        }
        let Some(label) = bake::label(face, name, *size as f32 / 4.) else {
            continue;
        };
        let first = spans.len() / 8;
        for span in &label.spans {
            for v in span {
                spans.extend_from_slice(&v.to_le_bytes());
            }
        }
        writeln!(
            table,
            "    ({}, {size}, {name:?}, {}, {}, {first}, {}),",
            *style as u8,
            label.width,
            label.height,
            label.spans.len()
        )
        .unwrap();
    }
    table.push_str("];\n");
    wanted.push_str("];\n");
    let mut cells = Vec::new();
    let mut led_table = String::from("static LEDS: &[(&str, u32, u32)] = &[\n");
    let mut led_wanted = String::from("#[cfg(test)]\nstatic REQUESTED_LEDS: &[&str] = &[\n");
    for name in &leds {
        writeln!(led_wanted, "    {name:?},").unwrap();
        let Some(face) = faces.get(&Style::Korail).filter(|f| bake::covers(*f, name)) else {
            continue;
        };
        let first = cells.len() / 32;
        for ch in name.chars() {
            for row in bake::led_cell(face, ch) {
                cells.extend_from_slice(&row.to_le_bytes());
            }
        }
        writeln!(
            led_table,
            "    ({name:?}, {first}, {}),",
            name.chars().count()
        )
        .unwrap();
    }
    led_table.push_str("];\n");
    led_wanted.push_str("];\n");
    fs::write(out.join("station_art.bin"), spans).unwrap();
    fs::write(out.join("station_led.bin"), cells).unwrap();
    fs::write(
        out.join("station_art.rs"),
        table + &wanted + &led_table + &led_wanted,
    )
    .unwrap();
}
