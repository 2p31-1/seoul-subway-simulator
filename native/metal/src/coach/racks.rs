use super::{Mesh, SIDES, family, tube, v};

pub(super) fn racks(m: &mut Mesh, code: &str, cab: bool, doors: &[f32]) {
    let code = family(code);
    // The older Rotem 217/258 and second-batch 762 retain full racks.
    // Dawonsys 245 (K2D) and 316 (K3) have none.
    let partial = match code {
        "K4" | "K5" | "K9" | "K9X" => true,
        "K2" | "K2S" | "K6" | "K7" | "K8" | "Kc" | "Kd" | "Kf" | "Kh" | "Ki" => false,
        _ if code.starts_with("K1") => false,
        _ => return,
    };

    let front = if cab { -7.96 } else { -9.66 };
    let clearance = 0.86 + 0.045;
    for i in 0..=doors.len() {
        let a = if i == 0 {
            front
        } else {
            doors[i - 1] + clearance
        };
        let b = doors.get(i).map_or(9.66, |z| z - clearance);
        if b - a < 0.45 {
            continue;
        }
        for s in SIDES {
            // Reduced layouts cover both central benches and just one
            // priority bench at each end, clear of the charging bay.
            let priority = (i == 0 && s < 0.0) || (i == doors.len() && s > 0.0);
            if partial && !priority && !(a < 0.0 && b > 0.0) {
                continue;
            }
            let mid = (a + b) * 0.5;
            let p = |x, y, z| v(s * x, y, z);
            let steel = 0xcad1d6;
            tube(m, p(1.103, 2.943, a), p(1.103, 2.943, b), 0.021, steel, 8);

            // Line 1's newer bucket-seat stock uses a ribbed pan instead
            // of the open longitudinal bars on the older cars.
            if code.starts_with("K1") {
                m.box_at(p(1.287, 2.938, mid), v(0.34, 0.022, b - a), 0xd6d9d7);
                for x in [1.17, 1.285, 1.4] {
                    m.box_at(p(x, 2.924, mid), v(0.009, 0.006, b - a), 0x929b9e);
                }
            } else {
                for j in 0..6 {
                    let x = 1.155 + j as f32 * 0.057;
                    m.box_at(p(x, 2.936, mid), v(0.024, 0.019, b - a), steel);
                }
            }

            // Braced ends tie the rolled lip back to vertical wall shoes.
            for z in [a + 0.022, b - 0.022] {
                m.box_at(p(1.455, 3.015, z), v(0.028, 0.238, 0.044), 0x959da0);
                m.beam(p(1.127, 2.923, z), p(1.452, 3.103, z), 0.026, 0.023, steel);
                m.box_at(p(1.275, 2.914, z), v(0.366, 0.031, 0.035), 0xb0b9bd);
            }
            if b - a > 2.0 {
                m.box_at(p(1.28, 2.915, mid), v(0.37, 0.03, 0.028), 0xb0b9bd);
            }
        }
    }
}
