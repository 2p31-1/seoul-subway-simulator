use super::{Frame, Mesh, Route, Stop, block};
use std::sync::OnceLock;

type BoxPart = ([f32; 3], [f32; 3], u32);
type Sweep = (f32, f32, Vec<[f32; 2]>, u32);

pub(super) fn station(m: &mut Mesh, route: &Route, stop: &Stop) {
    let data = if route.dir > 0 {
        include_str!(concat!(env!("OUT_DIR"), "/station-1.json"))
    } else {
        include_str!(concat!(env!("OUT_DIR"), "/station--1.json"))
    };
    let (boxes, sweeps): (Vec<BoxPart>, Vec<Sweep>) =
        serde_json::from_str(data).expect("exported station shell");
    let sample = |d| route.sample(stop.d + d);
    for ([d, x, y], size, colour) in boxes {
        block(m, sample(d), [x, y, 0.], size, colour);
    }
    for (start, end, profile, colour) in sweeps {
        let count = ((end - start) / 2.5).ceil() as usize;
        let mut a = sample(start);
        for i in 1..=count {
            let b = sample(start + (end - start) * i as f32 / count as f32);
            let at = |f: Frame, [x, y]: [f32; 2]| f.at(x, y, 0.);
            for pair in profile.windows(2) {
                m.quad(
                    at(a, pair[0]),
                    at(b, pair[0]),
                    at(b, pair[1]),
                    at(a, pair[1]),
                    colour,
                );
            }
            a = b;
        }
    }
}

pub(super) fn patch(x: f32, z: f32) -> bool {
    (5728.0..=5920.).contains(&x) && (896.0..=1280.).contains(&z)
}

pub(super) fn ground(x: f32, z: f32, base: f32) -> f32 {
    const MAP: &[u8; 97 * 193 * 8] = include_bytes!(concat!(env!("OUT_DIR"), "/hill.bin"));
    let cell = |i: usize, j: usize| {
        let k = (j * 97 + i) * 8;
        let rise = f32::from_le_bytes(MAP[k..k + 4].try_into().unwrap());
        let weight = f32::from_le_bytes(MAP[k + 4..k + 8].try_into().unwrap());
        base + (rise - weight * base).max(0.)
    };
    let (u, v) = ((x - 5728.) * 0.5, (z - 896.) * 0.5);
    let (i, j) = ((u as usize).min(95), (v as usize).min(191));
    let (u, v) = (u - i as f32, v - j as f32);
    if u + v <= 1. {
        (1. - u - v) * cell(i, j) + u * cell(i + 1, j) + v * cell(i, j + 1)
    } else {
        (u + v - 1.) * cell(i + 1, j + 1) + (1. - v) * cell(i + 1, j) + (1. - u) * cell(i, j + 1)
    }
}

pub(super) fn road(row: &mut [f32; 16]) {
    static LANES: OnceLock<Vec<([f32; 4], [f32; 8])>> = OnceLock::new();
    let lanes = LANES.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/wangsimni.json"))).unwrap()
    });
    if let Some((_, adjusted)) = lanes.iter().find(|(p, _)| row[..4] == *p) {
        row[..8].copy_from_slice(adjusted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn campus_covers_north_throat_without_raising_road_or_viaduct() {
        assert!(ground(5788., 995., 19.6) > 31.);
        assert!(ground(5820., 1140., 20.) > 30.);
        assert_eq!(ground(5791., 1140., 20.), 20.);
        assert_eq!(ground(5820., 1250., 20.), 20.);
        let mut row = [0.; 16];
        row[..4].copy_from_slice(&[5805.3, 1255.6, 5799.6, 1208.5]);
        road(&mut row);
        assert_eq!(row[6], 3.);
        assert!(row[0] + row[4] * 0.5 + 2.66 < 5808.);
    }
}
