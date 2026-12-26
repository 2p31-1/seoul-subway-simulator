//! What people put down by hand never stands in a ruled row. The small turns,
//! shifts and gaps come from the place itself, so that they are the same on
//! both ways of a line and whenever the scenery is built again. Things that a
//! city sets out alike (posts, lamps, racks) do not come through here.
use super::*;
use crate::geom::Matrix4;

/// A number up to `most` either way. Another `salt` draws it anew.
pub(super) fn sway(seed: u32, salt: u32, most: f64) -> f64 {
    (2. * share(seed, salt) - 1.) * most
}

/// `pose` moved `on` along its own front and turned, both within the slope it
/// stands on, so that no wheel leaves the ground.
pub(super) fn askew(pose: &Matrix4, on: f64, turn: f64) -> Matrix4 {
    let mut own = *Matrix4::new().make_rotation_y(turn);
    own.set_position(0., 0., on);
    *Matrix4::new().multiply_matrices(*pose, own)
}

/// One thing before a house, which hands over straight rows of pots and bags:
/// its place, turn and seed. None is a gap in the row.
pub(super) fn house(p: Vector3, yaw: f64, id: u32, kind: Alley) -> Option<(Vector3, f64, u32)> {
    let own = seed(p);
    let (along, out, turn) = match kind {
        Alley::Planter if chance(own, 40, 0.18) => return None,
        Alley::Planter => (0.08, 0.06, 0.),
        Alley::Sack => (0.03, 0.05, js::PI),
        // Meters and condensers are screwed to the wall.
        _ => return Some((p, yaw, id)),
    };
    let (s, c) = js::sin_cos(yaw);
    // Never toward the wall.
    let (u, v) = (sway(own, 41, along), out * share(own, 42));
    Some((v3(p.x + c * u + s * v, p.y, p.z - s * u + c * v), yaw + sway(own, 43, turn), own))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_before_houses_are_loose_and_always_the_same() {
        let (mut stand, mut tones, mut rows) = (0, [0; 3], 0);
        for i in 0..300 {
            let (yaw, x, z) = (f64::from(i) * 0.37, f64::from(i % 20) * 13.7, f64::from(i / 20) * 17.3);
            let (s, c) = js::sin_cos(yaw);
            for (kind, step, room) in [(Alley::Planter, 0.74, 0.5), (Alley::Sack, 0.46, 0.38)] {
                let row: Vec<_> = (0..4)
                    .filter_map(|k| {
                        let p = v3(x + c * step * f64::from(k), 2., z - s * step * f64::from(k));
                        let made = house(p, yaw, k, kind)?;
                        let again = house(p, yaw, k, kind).unwrap();
                        assert!(made.0.x == again.0.x && made.0.z == again.0.z && made.1 == again.1 && made.2 == again.2);
                        let (dx, dz) = (made.0.x - p.x, made.0.z - p.z);
                        // Out of the wall it stands before, never into it.
                        assert!(dx * s + dz * c > -1e-9 && js::hypot(&[dx, dz]) < 0.11 && made.0.y == p.y);
                        Some(made)
                    })
                    .collect();
                for pair in row.windows(2) {
                    assert!(js::hypot(&[pair[0].0.x - pair[1].0.x, pair[0].0.z - pair[1].0.z]) > room);
                }
                if kind == Alley::Planter {
                    stand += row.len();
                    row.iter().for_each(|r| tones[r.2 as usize % 3] += 1);
                    rows += usize::from(row.len() == 4);
                } else {
                    assert_eq!(row.len(), 4);
                }
            }
        }
        assert!((880..1080).contains(&stand), "{stand}");
        assert!((60..220).contains(&rows), "{rows}");
        assert!(tones.iter().all(|n| *n > stand / 5), "{tones:?}");
        let p = v3(1., 2., 3.);
        let fixed = house(p, 0.4, 7, Alley::Meters).unwrap();
        assert!(fixed.0.x == p.x && fixed.0.z == p.z && fixed.1 == 0.4 && fixed.2 == 7);
    }
}
