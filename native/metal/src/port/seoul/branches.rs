//! src/seoul/branches.ts
use crate::lines::{Dir, Network, Stop};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct Branch {
    pub key: String,
    pub index: usize,
    pub dir: Dir,
    pub junction: String,
    pub destination: String,
}

fn name(stops: &[Stop], i: isize) -> Option<&str> {
    stops.get(usize::try_from(i).ok()?).map(|s| s.name.as_str())
}

/// Ordered paths can share a trunk in either direction. Walk the common stops
/// until the first different successor. Never offer a different stopping pattern
/// (e.g. Line 9 express) as a physical junction.
pub fn branch_options(net: &Network, key: &str, origin: &str, dir: Dir) -> Vec<Branch> {
    let mut result = vec![];
    let Some(trunk) = key.get(..2).filter(|k| matches!(*k, "K1" | "K2" | "K5" | "Kc" | "Kf" | "Kj")) else { return result };
    let Some(line) = net.iter().find(|l| l.code == key) else { return result };
    let stops = &line.stops;
    let Some(start) = stops.iter().position(|s| s.name == origin) else { return result };
    let (start, way) = (start as isize, dir as isize);
    let mut paths: HashSet<Vec<&str>> = HashSet::new();
    for line in net {
        let k = &line.code;
        if k == key || !k.starts_with(trunk) {
            continue;
        }
        let target = &line.stops;
        let Some(index) = target.iter().position(|s| s.name == origin) else { continue };
        let circle = k == "K2";
        let mut add = |d: isize, junction: &str| {
            let next = name(target, index as isize + d).or_else(|| if circle { name(target, target.len() as isize - 2) } else { None });
            let Some(next) = next else { return };
            // North of Guro the Incheon and Sinchang lines can offer the
            // exact same continuation from a short working. Show it once.
            let path = if d == 1 {
                target[index..].iter().map(|s| s.name.as_str()).collect()
            } else {
                target[..=index].iter().rev().map(|s| s.name.as_str()).collect()
            };
            if !paths.insert(path) {
                return;
            }
            let destination = if circle {
                format!("{next} 방면 순환")
            } else {
                format!("{}행", if d == 1 { &target[target.len() - 1].name } else { &target[0].name })
            };
            result.push(Branch { key: k.clone(), index, dir: d as Dir, junction: junction.into(), destination });
        };
        if circle {
            add(1, origin);
            add(-1, origin);
            continue;
        }
        if key == "K2" {
            add(1, origin);
            continue;
        }
        if name(stops, start + way).is_none() {
            for d in [1, -1] {
                if name(target, index as isize + d) != name(stops, start - way) {
                    add(d, origin);
                }
            }
            continue;
        }
        let (mut a, mut b) = (start, index as isize);
        while let Some(next) = name(stops, a + way)
            && name(target, b + way) == Some(next)
        {
            a += way;
            b += way;
        }
        if let Some(next) = name(target, b + way)
            && Some(next) != name(stops, a - way)
        {
            add(way, &stops[a as usize].name);
        }
    }
    result
}
