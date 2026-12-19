//! src/train/passenger-transfer.ts
use super::passenger_art::*;
use super::printing::StopLabel;
use super::saloon_profile::saloon_profile_of;
use super::seated_load::{Stock, seat_density, seat_tier};
use crate::canvas::*;
use crate::js;
use crate::seoul::stock::{seoul_label, stock};
use std::collections::HashMap;
use std::sync::LazyLock;

// Seoul Metro, 수도권 도시철도 환승 데이터, 2025-03-17, unrestricted reuse.
// https://data.seoul.go.kr/dataList/OA-22521/F/1/datasetView.do
// Retain numeric alighting positions between different lines only when
// both directions are real neighbouring stations in the network. Group by
// line, interchange station, alighting direction and connecting line. Omit
// conflicting positions for different directions of the same connection.
static DOORS: LazyLock<HashMap<String, HashMap<String, String>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../../../src/train/transfer-doors.json")).expect("transfer doors"));

fn cars(code: &str) -> f64 {
    match code {
        "K2S" => 4.,
        "K2D" => 6.,
        _ => stock(line_of(code)).map_or(0., |s| s.cars as f64),
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Connection {
    pub code: String,
    /// `car-door`, as printed.
    pub position: String,
    pub car: f64,
    pub door: f64,
}
pub fn transfer_doors(code: &str, stops: &[StopLabel], i: f64, service: &str) -> Vec<Connection> {
    let (stop, towards, line) = (at(stops, i), at(stops, i + 1.), line_of(code));
    // Express trains can serve a different platform or run non-stop past
    // the adjacent station used for the data's direction key.
    let fast = code == "K9X" || ["급행", "특급", "직통"].iter().any(|w| service.contains(w));
    let (Some(stop), Some(towards), false) = (stop, towards, fast) else { return Vec::new() };
    let Some(row) = DOORS.get(&format!("{line}:{}:{}", stop.name, towards.name)) else { return Vec::new() };
    let count = cars(code);
    let connection = |id: &String| {
        let position = row.get(id)?;
        let (car, door) = position.split_once('-')?;
        Some(Connection { code: id.clone(), position: position.clone(), car: number(car), door: number(door) })
    };
    links(Some(stop)).iter().filter_map(connection).filter(|c| c.car <= count).collect()
}
// In place of guessed elevator or stair positions, show a schematic of
// the selected service and known alighting doors. Car numbers always rise
// left to right. This is not a projection of the station floor plan.
pub fn transfer_platform(p: &Pen, code: &str, stop: &StopLabel, links: &[Connection], car: &str, now: Option<f64>) {
    let line = line_of(code);
    let count = cars(code);
    let color = line_ink(line).unwrap();
    // Suseo (7HVuXm5Bjfs), Dongjak (JFPudC1PYYY) and Dongdaemun
    // History & Culture Park (AtS9SYdDJV4). Highlight the camera's coach.
    // Use boarding-position numbering throughout, including branch trains.
    let selected = number(car);
    let show_load = now.is_some() && matches!(line, "K2" | "K3" | "K4" | "K5" | "K7");
    let density = seat_density(now.unwrap_or(0.) / 3600., &stop.name, self::links(Some(stop)).len() as f64);
    let spec = Stock { code: line, number: if line == "K2" { "2045" } else { "" } };
    let row_size = saloon_profile_of(spec.code, spec.number).map_or(6., |s| s.count);
    let mut heading = Gradient::linear(0., 0., 640., 0.);
    heading.add_color_stop(0., color);
    heading.add_color_stop(1., css("#152238"));
    rect(p, 0., 0., 640., 360., css("#f0f1f2"), 0.);
    p.set_fill_style(&heading);
    p.fill_rect(0., 0., 640., 99.);
    dot(p, 74., 49., 36., WHITE);
    metro_label(p, &stop.code, 74., 50., 23., INK, 61., 700.);
    metro_label(p, &stop.name, 258., 34., 37., WHITE, 269., 700.);
    metro_label(p, &stop.en, 258., 74., 22., WHITE, 283., 500.);
    metro_label(p, if !links.is_empty() { "빠른 환승" } else { "객실 안내" }, 517., 35., 28., WHITE, 185., 700.);
    metro_label(p, if !links.is_empty() { "Transfer" } else { "Train info" }, 517., 71., 22., WHITE, 185., 500.);
    if links.is_empty() && selected != 0. {
        metro_label(p, "현재 위치", 206., 154., 26., INK, 130., 700.);
        metro_label(p, &format!("{}호차", js::string(selected)), 337., 153., 34., INK, 112., 700.);
        metro_label(p, &format!("Car {}", js::string(selected)), 466., 154., 23., INK, 104., 500.);
    }
    let span = 592. / count;
    for i in 0..count as usize {
        let i = i as f64;
        let x = 24. + span * i;
        let current = selected == i + 1.;
        if current {
            rect(p, x - 1., 213., span + 2., 74., INK, 7.);
        }
        let tier = if show_load { seat_tier(i, density, row_size, 6., spec) } else { 0. };
        let fill = if show_load { [css("#137bb2"), css("#19846b"), css("#bd552d")][tier as usize] } else { color };
        rect(p, x + 1., 220., span - 2., 62., fill, 5.);
        metro_label(
            p,
            &js::string(i + 1.),
            x + span / 2.,
            if show_load { 252. } else { 260. },
            if show_load { 19. } else { 24. },
            WHITE,
            span - 6.,
            700.,
        );
        if show_load {
            if current {
                rect(p, x + 1., 262., span - 2., 20., INK, 0.);
            }
            metro_label(p, ["여유", "보통", "혼잡"][tier as usize], x + span / 2., 273., 14., WHITE, span - 6., 700.);
        }
        for n in 0..4 {
            let n = n as f64;
            let open = links.iter().any(|c| c.car == i + 1. && c.door == n + 1.);
            rect(p, x + 3. + n * span / 4., 225., span / 4. - 6., 15., if open { css("#ffdb38") } else { css("#dce5ed") }, 2.);
            if open {
                path(
                    p,
                    css("#262c37"),
                    &[x + n * span / 4., 200., x + (n + 1.) * span / 4., 200., x + (n + 0.5) * span / 4., 218.],
                );
            }
        }
    }
    if links.is_empty() {
        return;
    }
    let dx = 590. / links.len() as f64;
    for (k, link) in links.iter().enumerate() {
        let k = k as f64;
        let x = 25. + dx * (k + 0.5);
        let name = seoul_label(&link.code);
        transfer_badge(p, &link.code, x - 41., 150., 27.);
        metro_label(p, &link.position, x + 30., 151., 35., INK, dx - 77., 700.);
        metro_label(p, &name.name, x, 309., 22., INK, dx - 6., 700.);
        metro_label(p, &name.en, x, 335., 15., INK, dx - 6., 550.);
    }
}
