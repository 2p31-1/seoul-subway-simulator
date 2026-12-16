use super::{
    Frame, GRANITE, LIT, Mesh, Route, STEEL, Stop, block, circle_column, level, offset, strip,
};

// Wikimedia Commons: 20240907 신분당선 강남역 승강장.jpg.
// Fit the lining to the common five-metre side-platform bays and their posts.
const FLOOR: f32 = 1.156;
const CEILING: f32 = 5.55;

pub(super) fn station(m: &mut Mesh, route: &Route, stop: &Stop) {
    if route.code != "Kg" || stop.name != "강남" {
        return;
    }
    let start = ((stop.d - stop.length * 0.5) / 5.).round() as i32;
    let end = ((stop.d + stop.length * 0.5) / 5.).round() as i32;
    for i in start..end {
        let d = i as f32 * 5.;
        let a = route.sample(d);
        let b = route.sample(d + 5.);
        for (rail, side) in [(0., -a.side), (offset(a), a.side)] {
            let x = |inset: f32| rail + side * (1.61 + inset);
            // Darker polished stone beside the doors, pale granite beyond the posts.
            level(m, a, b, x(0.23), x(3.37), FLOOR, GRANITE | 0xb2ada6);
            level(m, a, b, x(3.37), x(6.01), FLOOR, GRANITE | 0xddd8d0);
            if (i - start) % 2 == 0 {
                level(
                    m,
                    a,
                    route.sample(d + 0.22),
                    x(3.37),
                    x(6.),
                    FLOOR + 0.004,
                    0x716f70,
                );
                pillar(m, a, x(3.37), (i - start) % 8 == 4);
            }

            // White enamel above the screens and a dark kick plate on the back wall.
            for (inset, y, h, color) in [
                (0.16, 3.9, CEILING - 3.9, 0xdad9d6),
                (0.15, 4.12, 0.018, STEEL),
                (5.93, FLOOR, CEILING - FLOOR, 0xd4cfc9),
                (5.92, FLOOR, 0.115, 0x393739),
            ] {
                strip(m, a, b, x(inset), x(inset), y, y, 0., h, color);
            }
            level(m, a, b, x(0.16), x(5.93), CEILING, 0xd7d6cf);
            for j in 1..10 {
                let t = 0.16 + j as f32 * 0.58;
                level(m, a, b, x(t), x(t + 0.012), CEILING - 0.004, 0x656360);
            }
            for z in [1.25, 3.75] {
                block(
                    m,
                    a,
                    [x(4.64), CEILING - 0.02, z],
                    [2.08, 0.05, 0.13],
                    LIT | 0xfffbfa,
                );
                block(
                    m,
                    a,
                    [x(1.03), CEILING - 0.015, z],
                    [0.16, 0.04, 0.16],
                    LIT | 0xfff7eb,
                );
            }
        }
    }

    // Short ribbed warning pads line up with the actual boarding positions.
    for car in 0..route.cars {
        for &z in crate::coach::door_centres(&route.code) {
            let d =
                stop.d + route.car_length * (car as f32 - (route.cars - 1) as f32 * 0.5 + z / 20.);
            let f = route.sample(d);
            for (rail, side) in [(0., -f.side), (offset(f), f.side)] {
                let x = rail + side * 2.29;
                block(m, f, [x, FLOOR + 0.004, 0.], [0.32, 0.012, 1.76], 0xb57c26);
                for j in -2..=2 {
                    block(
                        m,
                        f,
                        [x + j as f32 * 0.06, FLOOR + 0.012, 0.],
                        [0.036, 0.008, 1.72],
                        0xe7ad43,
                    );
                }
            }
        }
    }
}

fn pillar(m: &mut Mesh, f: Frame, x: f32, signed: bool) {
    circle_column(m, f, x, FLOOR, 0.51, 0.14, STEEL);
    // Leave the shared station plaque and its lettering exposed.
    let pitch = (CEILING - FLOOR - 0.14) / 5.;
    for j in 0..5 {
        let y = FLOOR + 0.14 + j as f32 * pitch;
        let (low, high) = if signed && j == 1 {
            (y, 2.43)
        } else if signed && j == 2 {
            (3.35, y + pitch)
        } else {
            (y, y + pitch)
        };
        circle_column(m, f, x, low, 0.5, high - low, STEEL);
        circle_column(m, f, x, low, 0.506, high - low - 0.015, 0xe6e3df);
    }
}
