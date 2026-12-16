use super::super::{hash, level, strip};
use super::{Mesh, Route, Stop};

pub(super) fn paving(m: &mut Mesh, route: &Route, stop: &Stop) {
    for dir in [-1., 1.] {
        edge(m, route, stop, dir);
    }
}

fn edge(m: &mut Mesh, route: &Route, stop: &Stop, dir: f32) {
    const POLISHED: u32 = 73u32 << 24;
    let rail = if dir > 0. { -3.86 } else { 0. };
    let x = |inset: f32| rail - dir * (1.61 + inset);
    let sample = |south: f32| route.sample(stop.d + south * dir);

    for bay in 0..42 {
        let start = -105. + bay as f32 * 5.;
        let door = (1..41).contains(&bay);
        for i in 0..10 {
            let south = start + i as f32 * 0.5;
            let a = sample(south);
            let joint = sample(south + 0.494);
            let b = sample(south + 0.5);
            // Mix warm and neutral cuts of stone independently of the
            // slight darkening at the jambs. Ease one edge into the grout.
            let seed = hash(bay, i);
            let base = match (seed >> 8) % 3 {
                0 => 0xb6afa6,
                1 => 0xadaaa7,
                _ => 0xb1ada6,
            };
            let shade = if matches!(i, 2 | 7) { 0x101010 } else { 0 };
            let stone = base + (seed % 31) * 0x010101 - shade;
            let bevel = sample(south + 0.486);
            let (l, r) = (x(0.22), x(0.62));
            level(m, a, bevel, l, r, 1.153, POLISHED | stone);
            let edge = stone + 0x101010;
            strip(m, bevel, joint, l, l, 1.153, 1.151, r - l, 0., edge);
            level(m, joint, b, l, r, 1.151, 0x625e58);

            let fill = 0xcfc6bd + (seed % 16) * 0x010101;
            level(m, a, joint, x(0.93), x(1.02), 1.142, POLISHED | fill);
            level(m, joint, b, x(0.93), x(1.02), 1.142, 0x696770);
        }

        // Two silver leaves share a frame. Fold the bright aisle-side lip
        // down to the seal rather than overlaying a highlight on the lid.
        if door {
            let start = super::door_position(route, bay) - 2.5;
            let rim = 0x535154;
            for (lo, hi, color) in [
                (2., 2.01, rim),
                (2.01, 2.09, POLISHED | 0x99989c),
                (2.09, 2.102, POLISHED | 0xedece9),
                (2.102, 2.492, POLISHED | 0xd0d0d2),
                (2.492, 2.508, rim),
                (2.508, 2.52, POLISHED | 0xf2f1ec),
                (2.52, 2.91, POLISHED | 0xdadadd),
                (2.91, 2.99, POLISHED | 0x99989c),
                (2.99, 3., rim),
            ] {
                let a = sample(start + lo);
                let b = sample(start + hi);
                if color == rim {
                    level(m, a, b, x(0.93), x(1.02), 1.144, rim);
                    continue;
                }
                level(m, a, b, x(0.93), x(0.936), 1.144, rim);
                level(m, a, b, x(0.936), x(1.004), 1.146, color);
                let lip = x(1.004);
                let width = x(1.014) - lip;
                let glint = POLISHED | 0xf3f2ed;
                strip(m, a, b, lip, lip, 1.146, 1.146, width, -0.002, glint);
                level(m, a, b, x(1.014), x(1.02), 1.144, rim);
            }
        }
    }
}
