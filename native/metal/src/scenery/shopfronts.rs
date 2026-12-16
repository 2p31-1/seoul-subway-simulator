//! Named tenants from scripts/seoul/shopfronts.py (OSM + 소상공인시장진흥공단).
//! As in src/scene/shop-map.ts, edges, offsets and unreported floors are
//! estimates. The anchor is the host building, not a freestanding sign.
use super::{
    Cell, HashMap, LIT, Land, Mesh, OnceLock, REFLECT, Vec3, building, building_axes, hash, read,
};
use crate::fonts;

struct Shop {
    edge: u8,
    offset: f32,
    level: u8,
    name: String,
    kind: String,
    density: u8,
}

impl Shop {
    fn upstairs(&self) -> bool {
        matches!(self.kind.as_str(), "clinic" | "beauty" | "service" | "bar")
    }
}

fn shops() -> &'static HashMap<Cell, Vec<Shop>> {
    static INDEX: OnceLock<HashMap<Cell, Vec<Shop>>> = OnceLock::new();
    INDEX.get_or_init(|| {
        type Site = (i32, i32, u8, f32, u8, String, String, u8);
        let mut index = HashMap::<Cell, Vec<Shop>>::new();
        for (x, z, edge, offset, level, name, kind, density) in read::<Vec<Site>>("seoul-shops.bin")
        {
            // Leave the Seongsu station approaches to their bespoke facades.
            if (6000..7800).contains(&x) && (1700..2800).contains(&z) {
                continue;
            }
            index.entry((x, z)).or_default().push(Shop {
                edge,
                offset,
                level,
                name,
                kind,
                density,
            });
        }
        for group in index.values_mut() {
            // Stable priority from shopLayout in src/scene/shopfronts.ts.
            group.sort_by_key(|s| match (s.level, s.kind.as_str()) {
                (1.., _) => 0,
                (_, "cafe" | "bakery") => 1,
                _ if s.upstairs() => 3,
                _ => 2,
            });
        }
        index
    })
}

fn layout(group: &[Shop], floors: u8) -> Vec<(&Shop, u8)> {
    let mut placed: Vec<(&Shop, u8)> = Vec::new();
    for s in group {
        if s.level > floors {
            continue;
        }
        let limit = floors.min(1 + s.density + u8::from(s.upstairs()));
        let start = u8::from(s.upstairs() && s.density > 0 && floors > 1);
        for i in 0..limit {
            let floor = if s.level > 0 {
                s.level
            } else {
                1 + (start + i) % limit
            };
            if !placed
                .iter()
                .any(|(p, f)| *f == floor && p.edge == s.edge && (p.offset - s.offset).abs() < 8.)
            {
                placed.push((s, floor));
                break;
            }
        }
    }
    placed
}

pub(super) fn draw_block(m: &mut Mesh, land: &Land, row: &[f32; 8]) {
    let [x, z, w, l, yaw, h, kind, levels] = *row;
    let key = (x as i32, z as i32);
    let Some(group) = shops().get(&key) else {
        return building(m, land, row);
    };
    let (rail, distance) = land.nearest(x, z);
    // Keep the original glass treatment and its integral retail strip on
    // low-rise glass blocks. Only replace plain masonry storefronts.
    if kind != 0. || distance > 85. || rail.tunnel {
        return building(m, land, row);
    }
    let height = if h > 0. {
        h
    } else if levels > 0. {
        levels * 3.1
    } else {
        5. + (hash(key.0, key.1) % 6) as f32 * 2.7
    };
    let floors = if levels > 0. {
        levels
    } else {
        (height / 3.05).round().max(1.)
    };
    let pitch = (height / floors).min(4.);
    let placed = layout(group, floors as u8);
    if placed.is_empty() || pitch < 2.4 {
        return building(m, land, row);
    }

    // For masonry, kind 3 differs from 0 only in suppressing the generic
    // plaque and canopy. Never mutate the atlas or bypass building culling.
    let mut shell = *row;
    shell[6] = 3.;
    let before = m.vertices.len();
    building(m, land, &shell);
    if m.vertices.len() == before {
        return;
    }
    let base = Vec3::new(x, land.ground(x, z), z);
    let (r, f) = building_axes(yaw);
    for (shop, floor) in placed {
        let (right, out, depth) = match shop.edge {
            0 => (-r, -f, l),
            1 => (-f, r, w),
            2 => (r, f, l),
            3 => (f, -r, w),
            _ => continue,
        };
        let origin = base
            + right * shop.offset
            + out * (depth * 0.5)
            + Vec3::Y * (pitch * (floor - 1) as f32);
        // Keep oblique corner signs, but don't tessellate lettering on the
        // far side of a block or beyond reading distance from the line.
        let readable = distance < 50. && out.dot(rail.p - base) > -0.35 * distance;
        front(m, shop, origin, right, pitch, floor == 1, readable);
    }
}

// One scheme per category from the web fascia palette. The stacked bands
// above glazed entrances follow 서울연구원 건대입구역, 07F00313Dc10000생활.
fn palette(shop: &Shop) -> (u32, u32, u32) {
    match shop.kind.as_str() {
        "pharmacy" => (0xf6f9ed, 0xc32430, 0x247d56),
        "clinic" => (0x264461, 0xfff9ec, 0x58b7ba),
        "restaurant" => (0x9b2923, 0xfff3d9, 0xe9a943),
        "fastfood" => (0xb32124, 0xfff3d9, 0xffb11c),
        "bar" => (0x20202c, 0xffca48, 0xff4757),
        "market" => (0x156847, 0xf9f4cd, 0xf45135),
        "bank" => (0x1c5186, 0xf1faff, 0x39a2b6),
        "beauty" => (0xf2ddd2, 0x3d272f, 0xa85575),
        "fashion" => (0x292728, 0xfff9f1, 0x94745a),
        "estate" => (0xf5c92a, 0x252735, 0xba1c22),
        "laundry" => (0xd4eff0, 0x125799, 0x2b9291),
        "service" => (0x222e47, 0xeaf7ff, 0x2da99c),
        "cafe" => (0x342e2a, 0xfff3d9, 0x9d7457),
        "bakery" => (0x243751, 0xfff3d9, 0xb88552),
        _ => (0x354957, 0xfff3d9, 0x6a9eaa),
    }
}

fn front(
    m: &mut Mesh,
    shop: &Shop,
    origin: Vec3,
    right: Vec3,
    pitch: f32,
    entrance: bool,
    close: bool,
) {
    let up = Vec3::Y;
    let out = right.cross(up);
    let (base, ink, accent) = palette(shop);
    // The data generator reserves an 8 x 2 m bay. Clear the shell's 24 cm
    // piers; return the ends of the light box to the wall.
    let h = (pitch * 0.30).min(1.);
    let top = pitch - 0.04;
    let sign = origin + up * (top - h * 0.5);
    // Backlight pale panels instead of losing dark ink against them at night.
    let pale = matches!(
        shop.kind.as_str(),
        "pharmacy" | "beauty" | "estate" | "laundry"
    );
    m.cuboid(
        sign + out * 0.18,
        right,
        up,
        out,
        Vec3::new(7.72, h, 0.36),
        if pale { base | LIT } else { base },
    );
    let p = sign + out * 0.39;
    let mut panel = |center: Vec3, w: f32, height: f32, color| {
        let x = right * (w * 0.5);
        let y = up * (height * 0.5);
        m.quad(
            center - x - y,
            center + x - y,
            center + x + y,
            center - x + y,
            color,
        );
    };
    panel(p - up * (h * 0.44), 7.72, h * 0.10, accent | LIT);
    if entrance {
        let height = top - h;
        let door = origin + up * (height * 0.5);
        panel(door + out * 0.26, 7.72, height, 0x312e2e);
        for x in [-2.9, -1., 1., 2.9] {
            panel(
                door + out * 0.29 + right * x,
                1.78,
                height - 0.16,
                REFLECT | 0x52636a,
            );
        }
        panel(door + out * 0.32, 7.6, 0.07, accent);
    }
    if close {
        fonts::lettering(
            m,
            fonts::Weight::Bold.face(),
            &shop.name,
            p,
            right,
            up,
            7.12,
            h * 0.69,
            if pale { ink } else { ink | LIT },
            20.,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::{Atlas, Route};

    #[test]
    fn mapped_tenants_respect_reported_floors_and_reserved_bays() {
        let map = shops();
        assert!(map.len() > 6000);
        assert!(!map.contains_key(&(6971, 2303)));
        let block = layout(&map[&(8181, 2846)], 5);
        for (name, floor) in [("알파건대", 1), ("스타약국", 2), ("피부사랑의원", 3)] {
            assert!(block.iter().any(|(s, f)| s.name == name && *f == floor));
        }
        for tenants in map.values() {
            let placed = layout(tenants, 3);
            for (i, (s, f)) in placed.iter().enumerate() {
                assert!(s.level == 0 || s.level == *f);
                assert!(placed[..i].iter().all(|(p, other)| {
                    f != other || s.edge != p.edge || (s.offset - p.offset).abs() >= 8.
                }));
            }
        }
    }

    #[test]
    fn konkuk_replaces_generic_plaque_without_bypassing_track_clearance() {
        let atlas = Atlas::default();
        let route = Route::catalog()
            .into_iter()
            .find(|r| r.code == "K2")
            .unwrap();
        let stop = route.stops.iter().find(|s| s.code == "212").unwrap();
        let mut land = Land {
            atlas: &atlas,
            samples: (-12..=12)
                .map(|i| route.sample(stop.d + i as f32 * 20.))
                .collect(),
            campus: None,
            konkuk: Some(route.sample(stop.d)),
        };
        let row = [8181., 2846., 38., 19., -1194., 15., 0., 5.];
        let mut mesh = Mesh::default();
        draw_block(&mut mesh, &land, &row);
        let colors: Vec<_> = mesh
            .vertices
            .iter()
            .map(|v| {
                let words: &[u32] = bytemuck::cast_slice(std::slice::from_ref(v));
                words[6]
            })
            .collect();
        assert!(colors.contains(&0xc32430));
        assert!(
            !colors
                .contains(&[0x186140, 0x294677, 0x98312a, 0x553f2e][hash(8181, 2846) as usize % 4])
        );
        assert!(mesh.indices.len() / 3 < 4000);
        land.samples.truncate(1);
        land.samples[0].p = Vec3::new(row[0], 20., row[1]);
        let mut culled = Mesh::default();
        draw_block(&mut culled, &land, &row);
        assert!(culled.vertices.is_empty());
    }
}
