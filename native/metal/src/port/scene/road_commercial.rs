//! `src/scene/road-commercial.ts`.
use super::road_models::*;
use crate::geom::Geometry;
use crate::js;

const LAMP: i32 = 0xe9f7ff;
const RED: i32 = 0xd62328;
/// Bumper to bumper, front axle offset, wheelbase, tyre radii, half width.
fn dimensions(kind: RoadVehicle) -> [f64; 6] {
    match kind {
        RoadVehicle::Truck => [5.155, 1.388, 2.64, 0.323, 0.278, 0.87],
        RoadVehicle::Van => [5.255, 1.6375, 3.275, 0.364, 0.364, 0.9975],
        _ => [4.905, 1.493, 2.85, 0.337, 0.337, 0.93],
    }
}
// A coloured strip between two points on sloping glass or bodywork.
// Reverse each pair on the left so the visible face always points out.

fn pillar(k: &RoadKit, s: f64, a: Point, b: Point, width: f64, color: i32) {
    kit_macros!(k);
    let point = |[x, y, z]: Point, d: f64| [s * x, y, z + d * s * width / 2.];
    panel!(point(a, 1.), point(a, -1.), point(b, -1.), point(b, 1.), color);
}

fn block(k: &RoadKit, x: f64, y: f64, z: f64, w: f64, h: f64, l: f64, color: i32) {
    kit_macros!(k);
    let a = x - w / 2.;
    let b = x + w / 2.;
    let c = z - l / 2.;
    let d = z + l / 2.;
    let t = y + h;
    panel!([a, y, d], [b, y, d], [b, t, d], [a, t, d], color);
    panel!([b, y, c], [a, y, c], [a, t, c], [b, t, c], color);
    panel!([b, y, d], [b, y, c], [b, t, c], [b, t, d], color);
    panel!([a, y, c], [a, y, d], [a, t, d], [a, t, c], color);
    panel!([a, t, d], [b, t, d], [b, t, c], [a, t, c], color);
}
// Local +Z is the front. Distances are in metres. Wheelbase, length and
// height use the manufacturer's figures. Overhangs, wheels, pillars and
// lights are approximations from the side and three-quarter views.

pub fn commercial_body(kind: RoadVehicle, distant: bool) -> Geometry {
    let owned = road_kit(distant, false);
    let kit = &owned;
    kit_macros!(kit);
    let [length, axle, pitch, r1, r2, half] = dimensions(kind);
    let truck = kind == RoadVehicle::Truck;
    let van = kind == RoadVehicle::Van;
    let front = length * 0.5;
    if truck {
        porter(kit, distant);
    } else if van {
        staria(kit, distant);
    } else {
        k5(kit, distant);
    }
    for s in [-1., 1.] {
        for [z, r] in [[axle, r1], [axle - pitch, r2]] {
            let x = s * (half + 0.008);
            if distant {
                // Three panels keep a round contact silhouette even on the small
                // van and truck wheels. Retain a tread at each end for head-on views.
                let rim_at = |i: f64, d: f64| [x - s * d, r + r * js::cos(i * js::PI / 4.), z + s * r * js::sin(i * js::PI / 4.)];
                for i in steps(1., 7., 2.) {
                    panel!(rim_at(0., 0.), rim_at(i, 0.), rim_at(i + 1., 0.), rim_at(i + 2., 0.), TRIM);
                }
                for i in [1., 5.] {
                    panel!(rim_at(i + 2., 0.), rim_at(i, 0.), rim_at(i, 0.2), rim_at(i + 2., 0.2), TRIM);
                }
                side!(x + s * 0.006, z, r * 0.63, r * 0.78, r * 0.74, 0x838891);
                continue;
            }
            wheel!(x, z, r);
            if truck && z < 0. {
                // Narrower twin rear tyres. The inner rim is hidden by the outer.
                let tread = |i: f64, w: f64| [s * w, r + r * js::cos(i * js::PI / 6.), z + s * r * js::sin(i * js::PI / 6.)];
                for i in steps(0., 12., 1.) {
                    panel!(tread(i + 1., 0.636), tread(i, 0.636), tread(i, 0.46), tread(i + 1., 0.46), TRIM);
                }
                block(kit, s * 0.671, 0.096, z - 0.323, 0.356, 0.524, 0.036, TRIM);
                continue;
            }
            let arch = |i: f64, radius: f64| [x, r + radius * js::sin(i * js::PI / 10.), z + radius * js::cos(i * js::PI / 10.)];
            for i in steps(0., 10., 1.) {
                let a = if s > 0. { i } else { i + 1. };
                let b = if s > 0. { i + 1. } else { i };
                panel!(arch(a, r + 0.006), arch(b, r + 0.006), arch(b, r + 0.048), arch(a, r + 0.048), TRIM);
            }
        }
        if !distant {
            let z = if truck {
                1.986
            } else {
                if van {
                    1.476
                } else {
                    0.784
                }
            };
            let h = if truck {
                1.244
            } else {
                if van {
                    1.17
                } else {
                    0.914
                }
            };
            let x = s * (half + 0.098);
            block(kit, s * (half - 0.012), h, z, 0.204, 0.041, 0.075, TRIM);
            block(kit, x - 0.045 * s, h + 0.028, z, 0.161, if truck { 0.248 } else { 0.125 }, 0.132, PAINT);
            end!(z - 0.068, s * (half + 0.053), h + 0.043, 0.141, if truck { 0.205 } else { 0.09 }, TRIM);
            end!(z + 0.068, s * (half + 0.053), h + 0.047, 0.145, 0.025, LAMP, 0.48);
        }
    }
    end!(
        front,
        0.,
        if truck {
            0.457
        } else {
            if van {
                0.527
            } else {
                0.327
            }
        },
        0.491,
        0.114,
        0xffffff,
        0.,
        11.
    );
    end!(
        -front,
        0.,
        if truck {
            0.518
        } else {
            if van {
                0.644
            } else {
                0.421
            }
        },
        0.491,
        0.114,
        0xffffff,
        0.,
        11.
    );
    owned.complete()
}
// https://www.kia.com/kr/vehicles/k5/specification

fn k5(k: &RoadKit, distant: bool) {
    kit_macros!(k);
    belt!(PAINT, 0.139, 0.851, -2.354, 2.377, 0.368, 0.93, -2.434, 2.435);
    belt!(PAINT, 0.368, 0.93, -2.434, 2.435, 0.73, 0.924, -2.409, 2.389);
    belt!(PAINT, 0.73, 0.924, -2.409, 2.389, 0.881, 0.872, -2.262, 1.122);
    belt!(WINDOW, 0.881, 0.855, -2.02, 1.085, 1.383, 0.711, -0.912, 0.303);
    belt!(PAINT, 1.383, 0.716, -0.912, 0.303, 1.445, 0.604, -0.735, 0.123);
    end!(2.427, 0., 0.546, 1.382, 0.153, TRIM);
    end!(-2.442, 0., 0.726, 1.277, 0.029, RED, 0.52);
    if !distant {
        end!(2.443, 0., 0.225, 1.398, 0.266, 0xffffff, 0., 18.);
        end!(2.429, 0., 0.676, 1.147, 0.021, CHROME);
        end!(-2.438, 0., 0.223, 1.49, 0.082, TRIM);
        end!(-2.412, 0., 0.777, 1.58, 0.037, TRIM);
        end!(-2.416, 0., 0.774, 1.55, 0.015, RED, 0.53);
        end!(-2.447, 0., 0.608, 0.175, 0.029, CHROME);
    }
    for s in [-1., 1.] {
        end!(2.431, s * 0.674, 0.641, 0.343, 0.047, LAMP, 1.43);
        end!(-2.441, s * 0.705, 0.6995, 0.31, 0.055, RED, 0.84);
        pillar(k, s, [0.864, 0.881, -0.199], [0.72, 1.384, -0.24], 0.086, TRIM);
        if distant {
            continue;
        }
        pillar(k, s, [0.867, 0.881, 1.045], [0.722, 1.384, 0.274], 0.081, PAINT);
        pillar(k, s, [0.867, 0.881, -1.78], [0.722, 1.384, -0.86], 0.224, PAINT);
        pillar(k, s, [0.867, 0.881, -1.304], [0.722, 1.384, -0.728], 0.052, TRIM);
        side!(0.875 * s, -0.32, 0.879, 2.728, 0.021, CHROME);
        side!(0.938 * s, 0.01, 0.246, 2.14, 0.033, TRIM);
        for z in [-1.041, -0.211, 0.942] {
            side!(0.937 * s, z, 0.354, 0.013, 0.38, 0x485359);
            if z < 0. {
                side!(0.927 * s, z + 0.14, 0.742, 0.208, 0.036, CHROME);
            }
        }
        // Zigzag running lights and the swept vertical tail returns.
        let strip = |z: f64, x: f64, y: f64, u: f64, v: f64, col: i32| {
            let a = [x * s, y, z];
            let b = [u * s, v, z];
            let c = [u * s, v + 0.038, z];
            let d = [x * s, y + 0.038, z];
            if s * z > 0. {
                panel!(a, b, c, d, col, 1.14);
            } else {
                panel!(b, a, d, c, col, 1.14);
            }
        };
        strip(2.437, 0.518, 0.669, 0.613, 0.574, LAMP);
        strip(2.437, 0.613, 0.574, 0.807, 0.628, LAMP);
        strip(-2.446, 0.727, 0.503, 0.852, 0.708, RED);
        end!(2.439, s * 0.777, 0.281, 0.108, 0.184, TRIM);
        end!(-2.442, s * 0.693, 0.244, 0.25, 0.037, RED, 0.53);
        side!(0.906 * s, -2.184, 0.748, 0.221, 0.046, RED, 0.67);
        side!(0.946 * s, 0.007, 0.314, 1.916, 0.011, CHROME);
    }
}
// https://www.hyundai.com/kr/ko/e/vehicles/porter2/intro

fn porter(k: &RoadKit, distant: bool) {
    kit_macros!(k);
    belt!(TRIM, 0.304, 0.61, -2.48, 2.41, 0.682);
    belt!(PAINT, 0.262, 0.808, 0.411, 2.558, 0.649, 0.87, 0.411, 2.492);
    belt!(PAINT, 0.649, 0.87, 0.411, 2.492, 1.121, 0.852, 0.411, 2.385);
    belt!(WINDOW, 1.121, 0.829, 0.46, 2.39, 1.855, 0.747, 0.503, 1.874);
    belt!(PAINT, 1.855, 0.753, 0.503, 1.874, 1.97, 0.642, 0.546, 1.72);
    belt!(PAINT, 0.677, 0.854, -2.543, 0.317, 0.78);
    // Super Cab, extra-long 2WD. Leave the 2.86 m bed open above .78 m.
    block(k, 0., 0.78, -2.512, 1.711, 0.355, 0.061, PAINT);
    block(k, 0., 0.78, 0.283, 1.711, 0.355, 0.061, PAINT);
    if !distant {
        end!(2.564, 0., 0.336, 1.12, 0.236, TRIM);
        end!(2.483, 0., 0.762, 0.984, 0.041, CHROME);
        oval!(0., 0.91, 2.456, 0.087, 0.047, CHROME);
        end!(2.466, 0., 0.902, 0.129, 0.018, TRIM);
        end!(-2.547, 0., 0.859, 1.63, 0.041, CHROME);
        block(k, 0., 1.763, 0.333, 1.503, 0.064, 0.061, PAINT);
        block(k, 0., 0.508, -2.52, 1.672, 0.166, 0.07, TRIM);
    }
    for s in [-1., 1.] {
        block(k, s * 0.834, 0.78, -1.116, 0.047, 0.355, 2.812, PAINT);
        end!(2.515, s * 0.642, 0.668, 0.186, 0.142, LAMP, 1.44);
        end!(-2.561, s * 0.63, 0.5505, 0.26, 0.105, RED, 0.84);
        pillar(k, s, [0.838, 1.121, 0.913], [0.755, 1.855, 0.924], 0.073, TRIM);
        if distant {
            continue;
        }
        pillar(k, s, [0.838, 1.121, 2.323], [0.755, 1.855, 1.823], 0.115, PAINT);
        pillar(k, s, [0.838, 1.121, 0.571], [0.755, 1.855, 0.618], 0.152, PAINT);
        block(k, s * 0.722, 1.135, 0.333, 0.064, 0.628, 0.061, PAINT);
        side!(s * 0.864, -1.119, 0.85, 2.834, 0.031, CHROME);
        side!(s * 0.864, -1.119, 1.11, 2.834, 0.025, TRIM);
        for i in steps(0., 5., 1.) {
            side!(s * 0.869, 0.206 - i * 0.657, 0.73, 0.079, 0.121, 0x737c80);
        }
        for z in [-2.32, -0.15] {
            side!(s * 0.874, z, 0.794, 0.137, 0.049, 0xf9ae41, 0.26);
        }
        side!(0.876 * s, 0.924, 0.426, 0.016, 0.675, TRIM);
        side!(0.872 * s, 1.058, 0.998, 0.094, 0.089, TRIM);
        end!(2.509, s * 0.642, 0.645, 0.244, 0.33, TRIM);
        end!(2.518, s * 0.642, 0.868, 0.203, 0.054, 0xf5a546, 0.46);
        end!(2.565, s * 0.654, 0.368, 0.157, 0.062, LAMP, 0.57);
        end!(-2.565, s * 0.787, 0.556, 0.06, 0.098, 0xe87b1d, 0.57);
        end!(-2.553, s * 0.691, 0.919, 0.131, 0.106, TRIM);
        end!(-2.555, s * 0.691, 0.96, 0.1, 0.028, CHROME);
    }
}
// https://www.hyundai.com/kr/ko/e/vehicles/the-new-staria-hybrid/intro

fn staria(k: &RoadKit, distant: bool) {
    kit_macros!(k);
    belt!(TRIM, 0.142, 0.918, -2.54, 2.541, 0.31, 0.983, -2.603, 2.604);
    belt!(PAINT, 0.31, 0.983, -2.603, 2.604, 0.799, 0.9975, -2.591, 2.571);
    belt!(PAINT, 0.799, 0.9975, -2.591, 2.571, 1.018, 0.97, -2.569, 2.33);
    belt!(WINDOW, 1.018, 0.97, -2.569, 2.33, 1.853, 0.863, -2.409, 1.366);
    belt!(PAINT, 1.853, 0.871, -2.409, 1.366, 1.99, 0.705, -2.302, 1.169);
    end!(2.61, 0., 0.452, 1.678, 0.184, TRIM, 0., if distant { 0. } else { 18. });
    end!(2.55, 0., 0.834, 1.785, 0.038, LAMP, 1.29);
    if !distant {
        end!(2.599, 0., 0.325, 1.78, 0.071, TRIM);
        end!(-2.599, 0., 0.814, 1.47, 0.027, CHROME);
        end!(-2.614, 0., 0.471, 1.76, 0.036, TRIM);
        end!(-2.449, 0., 1.781, 0.692, 0.035, RED, 0.53);
    }
    for s in [-1., 1.] {
        for z in [-1.51, 0.443] {
            pillar(k, s, [0.979, 1.018, z], [0.874, 1.853, z + 0.03], 0.093, TRIM);
        }
        block(k, 0.876 * s, 0.77, -2.528, 0.119, 0.816, 0.154, TRIM);
        end!(2.613, s * 0.771, 0.456, 0.215, 0.15, LAMP, 1.35);
        end!(-2.618, s * 0.876, 0.895, 0.096, 0.42, RED, 0.84);
        if distant {
            continue;
        }
        pillar(k, s, [0.979, 1.018, 2.182], [0.874, 1.853, 1.241], 0.088, PAINT);
        pillar(k, s, [0.979, 1.018, -2.41], [0.874, 1.853, -2.291], 0.119, TRIM);
        pillar(k, s, [0.979, 1.018, -0.49], [0.874, 1.853, -0.46], 0.035, TRIM);
        side!(0.997 * s, -1.497, 0.776, 1.71, 0.042, TRIM);
        side!(0.992 * s, 0.45, 0.844, 0.338, 0.042, CHROME);
        for z in [-0.996, 0.43] {
            side!(1.002 * s, z, 0.324, 0.018, 0.456, TRIM);
        }
        for z in [0.21, 0.646] {
            side!(0.994 * s, z, 0.895, 0.186, 0.051, CHROME);
        }
        end!(2.611, s * 0.757, 0.416, 0.261, 0.23, TRIM);
        end!(2.617, s * 0.769, 0.517, 0.217, 0.016, TRIM);
        end!(2.617, s * 0.769, 0.447, 0.015, 0.169, TRIM);
        for i in steps(0., 4., 1.) {
            end!(-2.611, s * 0.876, 1.344 + i * 0.056, 0.089, 0.037, RED, 0.77);
        }
    }
}
