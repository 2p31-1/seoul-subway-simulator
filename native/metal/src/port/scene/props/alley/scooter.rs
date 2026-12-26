//! Parked delivery scooter. Rear rack and load: hbgXvh5uUIY 468 and 507 s.
//! Scale from a domestic 125 cc specification (1935 x 725 x 1125 mm,
//! saddle 764 mm, tyres 110/70-14 and 130/70-13). The body profile,
//! closed delivery case and two-tone trim are generic and estimated.
use super::*;

const IRON: u32 = 0x383a38;
const RUBBER: u32 = 0x242526;
const STEEL: u32 = 0x989995;
const WHITE: u32 = 0xd3d6cf;

// Sweep closed sections along the wheel axle or along the body. Winding
// follows the increasing angle first and the next profile station second.
fn sweep(n: usize, rings: usize, at: impl Fn(usize, f64, f64) -> Point) -> Arc<Geometry> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for i in 0..rings {
        for j in 0..n {
            let (s, c) = js::sin_cos(2. * js::PI * j as f64 / n as f64);
            vertices.extend(at(i, s, c));
            if i > 0 {
                let a = (i - 1) * n + j;
                let b = (i - 1) * n + (j + 1) % n;
                indices.extend([a, b, b + n, a, b + n, a + n]);
            }
        }
    }
    for i in [0, rings - 1] {
        let center = vertices.len() / 3;
        vertices.extend(at(i, 0., 0.));
        for j in 0..n {
            let a = i * n + j;
            let b = i * n + (j + 1) % n;
            indices.extend(if i == 0 { [center, b, a] } else { [center, a, b] });
        }
    }
    Arc::new(
        Geometry::from_lists(&indices, &vertices, None, None, None)
            .compute_vertex_normals()
            .bound(),
    )
}

fn wheel(n: usize, section: &[(f64, f64)]) -> Arc<Geometry> {
    sweep(n, section.len(), |i, s, c| {
        let (x, r) = section[i];
        [x, r * c, r * s]
    })
}

// Section: fore/aft, height, half width and half height.
fn body(n: usize, section: &[[f64; 4]]) -> Arc<Geometry> {
    sweep(n, section.len(), |i, s, c| {
        let [z, y, w, h] = section[i];
        [w * c, y + h * s, z]
    })
}

pub(super) fn draw(f: &Frame<'_>, seed: u32, lod: Lod) {
    use super::super::road_cars::street;
    use crate::scene::road_models::FLEET;
    // The body of the running fleet, once its materials are there. A `Batch` gives
    // the near one its distance bands.
    if f.batch.kit.has(FLEET) {
        let paint = street::delivery_spec().color(seed << 10);
        let at = *crate::geom::Matrix4::new().make_rotation_y(f.yaw).set_position(f.p.x, f.p.y, f.p.z);
        f.batch.add(street::delivery(lod != Lod::Near, true), FLEET, &at, paint);
        return;
    }
    static TYRE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        wheel(
            16,
            &[
                (-0.5, 0.189),
                (-0.38, 0.24),
                (-0.165, 0.255),
                (0.165, 0.255),
                (0.38, 0.24),
                (0.5, 0.189),
            ],
        )
    });
    static FAR: LazyLock<Arc<Geometry>> = LazyLock::new(|| wheel(8, &[(-0.5, 0.255), (0.5, 0.255)]));
    static RIM: LazyLock<Arc<Geometry>> = LazyLock::new(|| wheel(12, &[(-0.53, 0.164), (0.53, 0.164)]));
    static NOSE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        body(
            10,
            &[
                [0.055, 0.347, 0.154, 0.106],
                [0.211, 0.426, 0.204, 0.185],
                [0.327, 0.594, 0.209, 0.315],
                [0.434, 0.69, 0.222, 0.244],
                [0.581, 0.737, 0.188, 0.149],
                [0.699, 0.734, 0.108, 0.061],
            ],
        )
    });
    static REAR: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        body(
            10,
            &[
                [-0.874, 0.649, 0.118, 0.053],
                [-0.722, 0.63, 0.188, 0.095],
                [-0.485, 0.595, 0.218, 0.125],
                [-0.23, 0.52, 0.213, 0.186],
                [-0.084, 0.492, 0.158, 0.198],
                [0.053, 0.331, 0.147, 0.09],
            ],
        )
    });
    static SEAT: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        body(
            10,
            &[
                [-0.752, 0.744, 0.116, 0.043],
                [-0.596, 0.76, 0.182, 0.074],
                [-0.392, 0.748, 0.198, 0.069],
                [-0.22, 0.701, 0.175, 0.066],
                [-0.081, 0.682, 0.114, 0.046],
            ],
        )
    });
    static FAR_REAR: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        body(
            6,
            &[
                [-0.857, 0.643, 0.13, 0.073],
                [-0.481, 0.586, 0.202, 0.141],
                [-0.177, 0.478, 0.181, 0.213],
                [0.04, 0.312, 0.115, 0.075],
            ],
        )
    });
    static FAR_NOSE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        body(
            6,
            &[
                [0.054, 0.33, 0.154, 0.093],
                [0.254, 0.505, 0.189, 0.249],
                [0.437, 0.694, 0.209, 0.249],
                [0.68, 0.731, 0.103, 0.07],
            ],
        )
    });
    static FAR_SEAT: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        body(
            6,
            &[
                [-0.755, 0.75, 0.131, 0.051],
                [-0.45, 0.741, 0.19, 0.088],
                [-0.079, 0.691, 0.122, 0.059],
            ],
        )
    });
    let near = lod == Lod::Near;
    let tone = [0x9d392c, 0x414951, 0xd4d2c8][(seed % 3) as usize];
    for (z, width) in [(0.713, 0.11), (-0.607, 0.13)] {
        let p = [0., 0.255, z];
        shape(f, if near { &*TYRE } else { &*FAR }, p, [width, 1., 1.], RUBBER);
        if near {
            shape(f, &RIM, p, [width, 1., 1.], 0x66696a);
            for s in [-1., 1.] {
                let x = 0.54 * width * s;
                for i in 0..4 {
                    let (sn, cs) = js::sin_cos(i as f64 * js::PI / 2. + 0.24);
                    rod(f, [x, 0.255, z], [x, 0.255 + 0.142 * sn, z + 0.142 * cs], 0.017, STEEL);
                }
            }
        }
    }
    shape(f, if near { &*NOSE } else { &*FAR_NOSE }, [0.; 3], [1.; 3], tone);
    shape(f, if near { &*REAR } else { &*FAR_REAR }, [0.; 3], [1.; 3], tone);
    shape(f, if near { &*SEAT } else { &*FAR_SEAT }, [0.; 3], [1.; 3], RUBBER);
    f.block(0., 0.273, -0.06, 0.327, 0.089, 0.808, IRON);
    // Seat the bar in the screen base at both distances. Mirror stalks
    // start on its centreline, clear of the screen on either side.
    let bar_z = 0.43;
    f.block(0., 0.948, bar_z, 0.647, 0.047, 0.061, RUBBER);
    f.block(0., 0.986, 0.457, 0.231, 0.192, 0.044, 0x65757c);
    f.block(0., 0.996, -0.815, 0.535, 0.394, 0.471, IRON);
    f.block(0., 1.207, -0.815, 0.553, 0.052, 0.492, 0x535659);
    for x in [-0.078, 0.078] {
        rod(f, [x, 0.255, 0.713], [x, 0.617, 0.491], 0.037, STEEL);
    }
    f.block(0., 0.772, -0.825, 0.38, 0.061, 0.443, 0x747878);
    if !near {
        return;
    }
    // Braced rack, insulated box latches and plain retroreflective strips.
    for s in [-1., 1.] {
        rod(f, [0.162 * s, 0.628, -0.635], [0.162 * s, 0.767, -0.965], 0.023, STEEL);
        f.block(0.272 * s, 1.057, -0.815, 0.017, 0.046, 0.413, 0xc6bfa3);
        f.block(0.174 * s, 1.134, -1.055, 0.05, 0.101, 0.023, STEEL);
        f.block(0.135 * s, 0.909, -1.055, 0.167, 0.05, 0.018, 0xa34b3b);
        rod(f, [0.239 * s, 0.948, bar_z], [0.307 * s, 1.145, 0.418], 0.017, IRON);
        f.block(0.317 * s, 1.165, 0.406, 0.101, 0.061, 0.035, IRON);
        f.block(0.317 * s, 1.166, 0.388, 0.083, 0.048, 0.006, 0x9dabae);
        f.block(0.143 * s, 0.744, 0.609, 0.067, 0.041, 0.048, 0xc69c54);
    }
    f.block(0., 0.727, 0.689, 0.183, 0.065, 0.041, WHITE);
    f.block(0., 0.622, -0.873, 0.187, 0.065, 0.034, 0xb03529);
    f.block(0., 0.283, -0.403, 0.24, 0.145, 0.403, 0x555654);
    rod(f, [0.124, 0.237, -0.311], [0.16, 0.317, -0.82], 0.041, STEEL);
    f.block(0.157, 0.304, -0.678, 0.106, 0.082, 0.328, 0x686864);
    rod(f, [-0.093, 0.266, -0.147], [-0.26, 0.013, -0.244], 0.019, IRON);
    f.block(-0.26, 0.012, -0.244, 0.049, 0.024, 0.062, IRON);
}
