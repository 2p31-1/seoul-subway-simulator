use super::{Frame, GRANITE, Mesh, Vec3, axis};

// Jungdaecheon, OSM way 279019162, in the same Seoul metres as the
// two Samdong Bridge tracks (584256567 and 589046325). Both tracks
// cross near (19953, 17443), east of the K412 stop position.
const STREAM: [(f32, f32); 5] = [
    (19859.9, 17429.8),
    (19897.5, 17436.0),
    (19929.9, 17436.2),
    (19964.3, 17445.7),
    (19999.9, 17451.0),
];

fn centre(x: f32) -> f32 {
    for &[(a, z), (b, w)] in STREAM.array_windows() {
        if x <= b {
            return z + (w - z) * ((x - a) / (b - a)).max(0.);
        }
    }
    STREAM.last().unwrap().1
}

// Keep the standard elevated station deck, but not a generic pier pair
// in the opening. Include the lateral offset of both column footings.
pub(super) fn clear_span(f: Frame) -> bool {
    let p = axis(f);
    (19872.0..20000.0).contains(&p.x) && (p.z - centre(p.x)).abs() < 10.
}

// Replace only the eight 32 m terrain cells at the crossing. The 64 m
// DEM samples the banks (~93–94 m), not the channel. The stone facing
// follows Nuttari 169060156a; width and depth are visual estimates.
pub(super) fn terrain(m: &mut Mesh, corners: [Vec3; 4], colour: impl Fn(Vec3) -> u32) -> bool {
    let [nw, sw, se, ne] = corners;
    if !(19872.0..20000.0).contains(&nw.x) || !(17408.0..17472.0).contains(&nw.z) {
        return false;
    }

    const WATER: f32 = 91.5;
    let column = |i: usize| {
        let u = i as f32 / 32.;
        let north = nw.lerp(ne, u);
        let south = sw.lerp(se, u);
        let z = centre(north.x);
        let taper = ((north.x - 19872.).min(20000. - north.x) / 12.).clamp(0., 1.);
        std::array::from_fn::<_, 33, _>(|j| {
            let p = north.lerp(south, j as f32 / 32.);
            let distance = (p.z - z).abs();
            let cut = taper * ((7. - distance) / 3.).clamp(0., 1.);
            let y = p.y + (WATER - 0.65 - p.y) * cut;
            (p.with_y(y), cut > 0.)
        })
    };
    let mut left = column(0);
    for i in 1..=32 {
        let right = column(i);
        for j in 0..32 {
            let quad = [left[j], left[j + 1], right[j + 1], right[j]];
            let points = quad.map(|v| v.0);
            if quad.iter().any(|v| v.1) {
                if points.iter().any(|p| p.y >= WATER) {
                    m.tinted_quad(points, [GRANITE | 0x85786b; 4]);
                }
                if points.iter().any(|p| p.y < WATER) {
                    let [a, b, c, d] = points.map(|p| p.with_y(WATER));
                    m.quad(a, b, c, d, 0x084a7889);
                }
            } else {
                m.tinted_quad(points, points.map(&colour));
            }
        }
        left = right;
    }
    true
}
