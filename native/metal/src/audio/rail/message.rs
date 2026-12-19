//! The messages RailAudio (src/audio.ts) posts to its worklet, as JSON.
use super::{Camera, Cause, Derailment, Event, Frame};
use serde_json::Value;

// Numbers may arrive as booleans. JSON has no infinity and sends null.
fn number(v: &Value) -> f64 {
    v.as_f64()
        .or_else(|| v.as_bool().map(f64::from))
        .unwrap_or(f64::INFINITY)
}

pub(crate) fn frame(m: &Value) -> Option<Frame> {
    let n = |key: &str| number(&m[key]);
    let on = |key: &str| m[key].as_bool().unwrap_or(false);
    Some(Frame {
        at: m["at"].as_f64()?,
        speed: m["speed"].as_f64()?,
        position: m["position"].as_f64()?,
        camera: match m["camera"].as_str()? {
            "cab" => Camera::Cab,
            "passenger" => Camera::Passenger,
            "window" => Camera::Window,
            "front" => Camera::Front,
            _ => Camera::Exterior,
        },
        half: n("half"),
        ear_offset: n("earOffset"),
        passing: n("passing"),
        rate: m["rate"].as_f64()?,
        paused: on("paused"),
        volume: m["volume"].as_f64()?,
        station: n("station"),
        clearance: n("clearance"),
        tunnel: n("tunnel") != 0.,
        curve: m["curve"].as_f64()?,
        power: n("power"),
        regen: m["regen"].as_f64()?,
        air: m["air"].as_f64()?,
        cut_out: on("cutOut"),
        car: m["carIndex"].as_u64()? as usize,
        motor: on("motor"),
        cylinder: m["cylinder"].as_f64()?,
        side: m["side"].as_f64()?,
        doors: m["doors"].as_f64()?,
        drive: on("drive"),
        notch: m["notch"].as_i64()? as i32,
        derailment: m
            .get("derailment")
            .filter(|d| !d.is_null())
            .and_then(derailment),
    })
}

fn derailment(d: &Value) -> Option<Derailment> {
    Some(Derailment {
        cause: match d["cause"].as_str()? {
            "collision" => Cause::Collision,
            "buffer" => Cause::Buffer,
            _ => Cause::Overspeed,
        },
        speed: d["speed"].as_f64()?,
        side: d["side"].as_f64()?,
        elapsed: d["elapsed"].as_f64()?,
        duration: d["duration"].as_f64()?,
        car: d["car"].as_u64()? as usize,
        // The mixer does not use these.
        limit: 0.,
        position: 0.,
    })
}

pub(crate) fn event(name: &str) -> Option<Event> {
    Some(match name {
        "close" => Event::Close,
        "buzzer" => Event::Buzzer,
        "lock" => Event::Lock,
        "unlock" => Event::Unlock,
        "opened" => Event::Opened,
        "depart" => Event::Depart,
        "arrival" => Event::Arrival,
        "brake" => Event::Brake,
        "miss" => Event::Miss,
        "approach" => Event::Approach,
        "change" => Event::Change,
        _ => return None,
    })
}
