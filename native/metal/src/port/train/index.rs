//! src/train/index.ts (not ported yet)

#[cfg(test)]
mod tests {
    use super::super::automated::{automated_end, open_end};
    use super::super::equipment::{equipment, pantograph};
    use super::super::fleet::{get_train_spec, metro_car, rear_number};
    use super::super::geometry::CoachMesh;
    use super::super::intercity::{IntercityKind::*, intercity_cars};
    use super::super::nose::nose;
    use super::super::shell::{car_space, roof, sides_and_doors};
    use super::super::woojin::woojin_numbers;
    use crate::model::{CoachGeometry, CoachVertex};
    use crate::oracle::{Value, check};

    fn crc(bytes: &[u8]) -> f64 {
        let mut crc = flate2::Crc::new();
        crc.update(bytes);
        crc.sum() as f64
    }
    fn digest(g: &CoachGeometry, plain: bool) -> Value {
        // The web has no padding, and no doors or texture on background trains.
        let strip = |v: &CoachVertex| {
            let mut v = *v;
            v.normal[3] = 0;
            v.color[3] = 0;
            if plain {
                v.uv = [0.; 2];
                v.slide = [0; 2];
            }
            v
        };
        let vertices: Vec<_> = g.vertices.iter().map(strip).collect();
        let (c, r) = (g.sphere.center, g.sphere.radius);
        let counts = [g.vertices.len(), g.indices.len()].map(|n| n as f64);
        let sums = [bytemuck::cast_slice(&vertices), bytemuck::cast_slice(&g.indices)].map(crc);
        [counts[0], counts[1], sums[0], sums[1], c.x, c.y, c.z, r].into()
    }
    fn mesh(detailed: bool, distant: bool, rear: bool, draw: impl Fn(&CoachMesh)) -> Value {
        let m = CoachMesh::new(detailed, distant, rear);
        draw(&m);
        let parts = m.take().parts().map(|g| if g.indices.is_empty() { Value::Null } else { digest(&g, false) });
        parts.into()
    }

    #[test]
    fn bodies_same_as_web() {
        check("train/body", |case, input| {
            if let Some(kind) = input["kind"].some() {
                let kind = match kind.text() {
                    "ktx" => Ktx,
                    "sancheon" => Sancheon,
                    "eum" => Eum,
                    "cheongryong" => Cheongryong,
                    "mugunghwa" => Mugunghwa,
                    "itx" => Itx,
                    _ => panic!("{case}"),
                };
                let cars = intercity_cars(kind).into_iter().map(|c| {
                    let mesh = digest(&c.model.build(), true);
                    Value::object([("length", c.length.into()), ("reverse", c.reverse.into()), ("mesh", mesh)])
                });
                return cars.collect::<Vec<_>>().into();
            }
            let code = input["code"].text();
            let f = &get_train_spec(code, input["vehicle"].some().map(Value::text));
            let mut meshes = vec![];
            for (mode, detailed, distant) in [("plain", false, false), ("detailed", true, false), ("distant", false, true)] {
                for role in ["lead", "coach", "rear"] {
                    let (cab, rear) = (role != "coach", role == "rear");
                    let g = &car_space(f, cab);
                    let mut add = |part: &str, draw: &dyn Fn(&CoachMesh)| {
                        meshes.push((format!("{mode} {role} {part}"), mesh(detailed, distant, rear, draw)));
                    };
                    add("sides", &|m| sides_and_doors(m, f, g, cab, rear));
                    add("roof", &|m| roof(m, f, g));
                    if f.code != "Kp" {
                        add("equipment", &|m| equipment(m, f, g, cab));
                    }
                    if cab {
                        add("face", &|m| {
                            let draw = || if open_end(&f.code) { automated_end(m, f, g, rear, false) } else { nose(m, f, g, rear) };
                            if role == "lead" && f.code.starts_with('K') { m.front_lamps(draw) } else { draw() }
                            if f.code == "Kk" {
                                automated_end(m, f, g, true, true)
                            }
                        });
                    }
                }
            }
            if f.wire != 0. {
                meshes.push(("pantograph".into(), mesh(false, false, false, |m| pantograph(m, f))));
            }
            if code == "K5" {
                meshes.extend((0..8).map(|i| (format!("number {i}"), mesh(false, false, false, |m| woojin_numbers(m, f, i as f64)))));
            }
            let cars: Vec<Option<String>> = (0..f.count as usize).map(|i| metro_car(f, i as f64)).collect();
            let n = [f.count, f.length, f.width, f.height, f.floor, f.gauge, f.wire, f.door_width];
            let paint = [f.body, f.band, f.accent, f.seat, f.back, f.deck, f.grip];
            let spec = [n.to_vec(), f.doors.clone(), paint.to_vec()].concat();
            let text = [&f.code, &f.series, &f.number].map(|s| &**s);
            Value::object([("text", text.into()), ("spec", spec.into()), ("rear", rear_number(f).into()), ("cars", cars.into()), ("meshes", Value::Object(meshes))])
        });
    }
}
