//! src/scene/heungseon-wood.ts
use super::geometry::*;
use super::seoul_facades::tree;
use super::verge::{FOLIAGE, VergeLand, verge_land};
use crate::js;

// Wooded slope west of the U Line between the bend at Heungseon and City
// Hall. Frames 1011–1032 s of the front view BxtZRlTuhHQ show the crowns
// from close behind the handrail to well above it. Metres run from
// Heungseon. The width of the wood and the tree heights are estimates.
const FROM: f64 = 250.;
const TO: f64 = 560.;
/// Offset from the track and height of each row.
const ROWS: [(f64, f64); 5] = [(13., 8.5), (19., 10.5), (27., 12.), (36., 13.5), (47., 14.5)];

pub fn heungseon_wood(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if c.line.code != "Kj" || !b.kit.has(FOLIAGE) {
        return;
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.name == "흥선") else {
        return;
    };
    // City Hall lies ahead against the listed order of the line.
    let way = -c.dir;
    let near = js::min((a - st.d) * way, (z - st.d) * way);
    let far = near + z - a;
    if far < FROM || near > TO {
        return;
    }
    let land = verge_land(c);
    let blocked = |l: &VergeLand, u: f64, v: f64, w: f64| {
        !(l.planting_clear)(u, v, w)
            || l.street.as_ref().is_some_and(|on| on(u, v))
            || l.roof_at.as_ref().is_some_and(|at| at(u, v) > f64::NEG_INFINITY)
    };
    let end = js::min(far, TO);
    for i in js::upto(js::ceil(js::max(near, FROM) / 5.2), f64::INFINITY, 1.).take_while(|i| i * 5.2 < end) {
        for (j, (offset, height)) in ROWS.into_iter().enumerate() {
            let rng = random(js::imul(i as i32 * 7 + j as i32, 2654435761_u32 as i32) as f64);
            let p = c.frame(st.d + way * (i * 5.2 + rng.next() * 3.));
            let x = way * (offset + rng.next() * 5.);
            let (u, v) = (p.x - p.dz * x, p.z + p.dx * x);
            let h = height * (0.86 + rng.next() * 0.3);
            let w = h * (0.62 + rng.next() * 0.16);
            if land.as_deref().is_some_and(|l| blocked(l, u, v, w)) {
                continue;
            }
            let ground = land.as_ref().and_then(|l| l.ground.as_ref()).map(|at| at(u, v));
            tree(b, u, ground.unwrap_or(p.y - 7.), v, h, &rng, w, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::{Material, Surfaces};
    use crate::oracle::{Value, check, course, model};
    use crate::scene::gwangun_verge::gwangun_verge;
    use crate::scene::verge::set_verge_land;

    /// Both woods, on sloping ground with houses, streets and forbidden spots.
    #[test]
    fn same_as_web() {
        check("scene/planted-verges", |_, input| {
            let kit = Surfaces::open();
            kit.set("Seoul foliage", Material::standard());
            let c = course(input);
            if input["grounded"].bool() {
                set_verge_land(
                    &c,
                    VergeLand {
                        ground: Some(Box::new(|x, z| 14. + x * 0.0002 + 0.6 * js::sin(x * 0.021 + z * 0.013))),
                        planting_clear: Box::new(|x, z, w| js::abs(js::sin(x * 0.03 + z * 0.05)) * 20. > w * 0.4),
                        roof_at: Some(Box::new(
                            |x, z| if js::sin(x * 0.011 - z * 0.017) > 0.8 { 20. } else { f64::NEG_INFINITY },
                        )),
                        street: Some(Box::new(|x, z| js::sin(x * 0.05 + z * 0.02) > 0.9)),
                        rail_pier_clear: None,
                        water: None,
                        joins: None,
                    },
                );
            }
            let span = |s: &Value| {
                let s = s.nums();
                let b = Batch::new(&c, &kit, "시험");
                gwangun_verge(&b, s[0], s[1]);
                heungseon_wood(&b, s[0], s[1]);
                model(&b.finish(), &kit)
            };
            Value::List(input["spans"].list().iter().map(span).collect())
        });
    }
}
