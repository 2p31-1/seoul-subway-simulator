use super::{Mesh, Vec3};

// Jungnangcheon, looking south from Seoul archive 06J02911Bb52000
// (EXIF x=6385, z=-13758). East is the broad reed shelf in the foreground.
// West/east intersections of jangam.banks in seoul-han-water.bin at the
// terrain rows. Path widths and the reed margin are visual approximations.
const NORTH: f32 = -13760.;
const BANKS: [(f32, f32); 12] = [
    (6343., 6384.),
    (6337., 6384.),
    (6335., 6386.),
    (6334., 6389.),
    (6334., 6391.),
    (6333., 6394.),
    (6336., 6395.),
    (6346., 6397.),
    (6365., 6410.),
    (6383., 6427.),
    (6398., 6439.),
    (6413., 6455.),
];

// Replace only intersecting 32 m terrain cells. Clamp each cross-section
// to the cell and meet the original mesh at both ends of the reach.
pub(super) fn terrain_cell(m: &mut Mesh, [nw, sw, se, ne]: [Vec3; 4]) -> bool {
    let row = ((nw.z - NORTH) / 32.).floor() as i32;
    if !(0..BANKS.len() as i32 - 1).contains(&row) {
        return false;
    }
    let (w0, e0) = BANKS[row as usize];
    let (w1, e1) = BANKS[row as usize + 1];
    if ne.x <= w0.min(w1) - 32. || nw.x >= e0.max(e1) + 48. {
        return false;
    }
    let section = |left: Vec3, right: Vec3, west: f32, east: f32| {
        // Same approximate stream stage as src/scene/riverside.ts.
        let stage = 29. - (left.z + 14304.) * 0.0026;
        let end = left.z == NORTH || left.z == NORTH + 32. * (BANKS.len() - 1) as f32;
        let profile = [
            (west - 32., 0.),
            (west - 15., 1.5),
            (west - 13., 1.5),
            (west - 10., 1.5),
            (west, 0.),
            (east, 0.),
            (east + 16., 0.9),
            (east + 23., 1.5),
            (east + 26., 1.5),
            (east + 28., 1.5),
            (east + 48., 0.),
        ];
        std::array::from_fn::<_, 13, _>(|i| {
            let x = match i {
                0 => left.x,
                12 => right.x,
                _ => profile[i - 1].0.clamp(left.x, right.x),
            };
            let ground = left.lerp(right, (x - left.x) / 32.);
            if end || x <= west - 32. || x >= east + 48. {
                return ground;
            }
            let k = profile.partition_point(|q| q.0 < x);
            let ((a, h), (b, j)) = (profile[k - 1], profile[k]);
            let y0 = if k == 1 { ground.y } else { stage + h };
            let y1 = if k == 10 { ground.y } else { stage + j };
            ground.with_y(y0 + (y1 - y0) * ((x - a) / (b - a)))
        })
    };
    let a = section(nw, ne, w0, e0);
    let b = section(sw, se, w1, e1);
    let colours = [
        0x837f69, 0x75764b, 0x67876d, 0xa75e56, 0x79804d, 0x084a7889, 0xb59a65, 0x838154, 0xa75e56,
        0x67876d, 0x75764b, 0x837f69,
    ];
    for (i, colour) in colours.into_iter().enumerate() {
        if a[i].x != a[i + 1].x || b[i].x != b[i + 1].x {
            m.quad(a[i], b[i], b[i + 1], a[i + 1], colour);
        }
    }
    true
}
