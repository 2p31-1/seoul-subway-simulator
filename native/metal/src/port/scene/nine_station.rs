//! Underground stations of Line 9 (src/scene/nine-station.ts).
use super::geometry::{tint, Batch, Sweep, HALF, P, P3, PI, WHITE};
use super::korean_signs::address;
use super::open_station::{Apron, Bench};
use super::platform_details::platform_details;
use super::signs::{SignKey, Signs};
use super::spare_cars::{car_centres, chains};
use super::station_survey::{station_survey, Lights};
use crate::course::Platform;
use crate::geom::color;
use crate::js;
use crate::material::Mat;

// Yeouido and Saetgang have a broad, ribbed light box and recessed pairs
// above the doors. Bongeunsa uses a narrow strip and Seokchon square lights.
// Dimensions and spacing are estimates from platform views, not surveys.
pub fn nine_station(
    b: &Batch,
    st: &Platform,
    aprons: &[Apron],
    labels: &Signs,
    a: f64,
    z: f64,
    f: f64,
    y: f64,
    wall: f64,
    far_wall: f64,
    bench: Bench,
) {
    let code = address(&st.stop.code);
    let first = code <= 925.;
    let third = code >= 931.;
    let roof = f + 3.25;
    let mid = st.d;
    let train = &b.course.line.train;
    let cars = car_centres(&b.course, st);
    let paired = matches!(st.siding.as_deref(), Some("outer" | "inner"));
    // Platform photos in docs/photo-audit/airport.md. Use the phase for unobserved details.
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    // Only a side platform identifies the direction. An island uses
    // common details independent of the current train.
    let split = st.layout.as_deref() == Some("side") && st.side < 0. && matches!(st.siding.as_deref(), None | Some("through" | "bypass"));
    let detail = |side: f64| platform_details(&b.course.line.code, &st.stop.code, if split { side * b.course.dir } else { 0. });
    let finish = survey.tile.unwrap_or(if code == 915. { 0xecf1f4 } else if first { 0xf4ecdf } else { 0xfafcfa });
    let wall_paint = tint(finish, 3.3);
    let pitches = |pitch: f64, offset: f64| js::upto(mid + offset + js::ceil((a + 0.5 - mid - offset) / pitch) * pitch, z - 0.5, pitch);
    // The track box continues above the passenger-side suspended ceiling.
    b.sweep(Mat::CEMENT, a, z, &[P(wall, y), P(far_wall, y)], 0x454749, 2., 3.2);
    for (x, s) in [(wall, 1.), (far_wall, -1.)] {
        let panel = detail(s).tile;
        let side = aprons.iter().any(|p| p.left == x || p.right == x);
        b.sweep(
            if side { Mat::PAINT } else { Mat::CEMENT },
            a,
            z,
            &[P3(x, -0.41, 0.18), P3(x, f, 0.58), P3(x, f + 1.73, 1.2), P3(x, roof, 0.98), P3(x, y, 0.25)],
            if side { tint(panel.map_or(wall_paint, |p| tint(p, 3.3)), 1.35) } else { color(0x888a89) },
            1.8,
            3.2,
        );
        let face = x + s * 0.015;
        if side {
            for h in [0.13, 0.84, 1.63, 2.42, 3.21] {
                b.sweep(Mat::BASE, a, z, &[P(face, f + h - 0.012), P(face, f + h)], 0x686866, 1., 3.2);
            }
            for d in pitches(2.4, 0.) {
                b.box_(Mat::BASE, d, face, f + 1.63, 0.012, 3.21, 0.012, 0x696967);
            }
            b.sweep(Mat::GRANITE, a, z, &[P(x + s * 0.024, f), P(x + s * 0.024, f + 0.13)], 0x515454, 1., 3.2);
            b.sweep(Mat::STRIP, a, z, &[P(x + s * 0.07, roof - 0.25), P(x + s * 0.07, roof - 0.2)], 0xf5fffd, 1., 3.2);
        } else {
            for h in [0.42, 0.71, 3.84] {
                b.sweep(Mat::STEEL, a, z, &[P(face, h), P(face, h + 0.11)], 0x494f53, 1., 3.2);
            }
        }
        for d in pitches(12., 3. * b.course.dir) {
            if side && js::abs(d - mid) >= 13. && js::abs(d - mid) <= 21. {
                continue;
            }
            let h = f + 1.55;
            let inset = side && panel.is_some() && first;
            if inset {
                b.box_(Mat::BASE, d, x + s * 0.024, h, 0.018, 0.814, 1.614, 0x5a5650);
            } else {
                b.box_(Mat::STEEL, d, x + s * 0.047, h, 0.077, 0.836, 1.65, 0x6e7174);
            }
            let offset = if inset { 0.036 } else { 0.092 };
            b.face(labels.name_for(s < 0.), d, x + s * offset, h, 1.6, 0.8, s * HALF, WHITE, 0.);
            // Glazed lightbox frame and clips on the observed side only.
            if side && panel.is_some() && (code == 926. || code == 931. || code == 938.) {
                for o in [-1., 1.] {
                    b.box_(Mat::STEEL, d + o * 0.813, x + s * 0.095, h, 0.044, 0.834, 0.029, 0xb8b5b1);
                    b.box_(Mat::STEEL, d + o * 0.63, x + s * 0.104, h + 0.392, 0.036, 0.061, 0.043, 0x777776);
                    if code == 938. {
                        b.box_(Mat::STEEL, d + o * 0.63, x + s * 0.104, h - 0.392, 0.036, 0.061, 0.043, 0x777776);
                    }
                }
            }
            if code == 906. && panel.is_some() && s * b.course.dir == -1. && js::abs(d - mid) < 4. {
                // Rescue equipment under the name on the Magongnaru side.
                b.box_(Mat::STEEL, d, x + s * 0.104, f + 0.655, 0.18, 0.97, 1.57, 0x858487);
                b.box_(Mat::PAINT, d, x + s * 0.201, f + 1.041, 0.024, 0.165, 1.53, 0xb42621);
                for o in [-0.49, 0., 0.49] {
                    b.box_(Mat::GLASS, d + o, x + s * 0.207, f + 0.611, 0.036, 0.625, 0.459, 0xb8d4d9);
                }
            }
        }
        if side {
            for d in pitches(24., 8.8 * b.course.dir) {
                if js::abs(d - mid) >= 12. && js::abs(d - mid) <= 23. {
                    continue;
                }
                b.box_(Mat::STEEL, d, x + s * 0.045, f + 1.56, 0.08, 1.02, 4.06, 0x696d6e);
                b.face(labels.map, d, x + s * 0.093, f + 1.56, 3.98, 0.96, s * HALF, WHITE, 0.);
            }
        }
    }
    // Positive s points from the glazing into the walking area.
    let door_bay = |edge: f64, s: f64, cross: bool| {
        let at = |u: f64| edge + s * u;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(at(0.058), roof), P(at(0.058), f + 2.94), P(at(0.308), f + 2.94), P(at(0.308), roof)],
            0x292b31,
            1.,
            3.2,
        );
        for h in js::upto(2.97, 3.25, 0.044) {
            b.sweep(Mat::PAINT, a, z, &[P(at(0.313), f + h), P(at(0.313), f + h + 0.013)], 0x656771, 1., 3.2);
        }
        b.sweep(Mat::GRANITE, a, z, &[P(at(0.31), f + 0.006), P(at(0.46), f + 0.006)], 0x7a7e81, 1., 3.2);
        if code == 925. {
            b.sweep(Mat::PAINT, mid - 5., mid + 5., &[P(at(2.2), f + 0.014), P(at(2.39), f + 0.014)], 0xb3374a, 1., 3.2);
        }
        if code == 915. {
            b.sweep(Mat::RIBS, a, z, &[P(at(1.82), f + 0.011), P(at(2.12), f + 0.011)], tint(0xfff8e6, 1.64), 0.3, 3.2);
        }
        // Six tactile tiles per doorway, aligned to the same rolling-stock
        // coordinates as the sliding leaves, including the opposite platform.
        for car in &cars {
            for off in &train.doors {
                let d = car - off;
                b.sweep_with(
                    Mat::BUMPS,
                    d - 0.90,
                    d + 0.90,
                    &[P(at(0.58), f + 0.014), P(at(0.88), f + 0.014)],
                    tint(if code == 924. { 0xffbf35 } else { 0xfff5e6 }, 1.64),
                    0.30,
                    2.,
                    Sweep { uv_origin: d, ..Sweep::default() },
                );
                for o in [-1., 1.] {
                    let q = d + o * 0.746;
                    b.sweep_with(
                        Mat::PAINT,
                        q - 0.148,
                        q + 0.148,
                        &[P(0., f + 0.017), P(-s * 0.125, f + 0.017)],
                        0x292729,
                        1.,
                        0.148,
                        Sweep {
                            shift: Some(&|_| at(0.875)),
                            stretch: Some(&|t| js::max(0., 1. - js::abs(t - q) / 0.148)),
                            ..Sweep::default()
                        },
                    );
                }
                if first {
                    for delta in [-0.46, 0.46] {
                        b.box_(Mat::STEEL, d + delta, at(0.77), roof - 0.024, 0.246, 0.052, 0.63, 0x87878b);
                        b.box_(Mat::LAMP, d + delta, at(0.77), roof - 0.054, 0.168, 0.022, 0.42, 0xf4fcff);
                        for o in [-1., 1.] {
                            b.pole(Mat::LAMP, d + delta + 0.21 * o, at(0.77), roof - 0.054, 0.083, 0.021, 0xf4fcff);
                        }
                    }
                } else if !third {
                    b.pole(Mat::STEEL, d, at(0.79), roof - 0.028, 0.162, 0.06, 0x888889);
                    b.pole(Mat::LAMP, d, at(0.79), roof - 0.06, 0.128, 0.022, 0xfafaff);
                }
            }
        }
        if third {
            for d in pitches(3., 1.5) {
                for u in [0.87, 2.63] {
                    if cross && u > 2. {
                        b.box_(Mat::STEEL, d, at(u), roof - 0.018, 1.34, 0.04, 0.236, 0x77787b);
                        b.box_(Mat::STRIP, d, at(u), roof - 0.04, 1.28, 0.016, 0.17, 0xf3fbff);
                        continue;
                    }
                    b.box_(Mat::STEEL, d, at(u), roof - 0.018, 0.674, 0.04, 0.674, 0x77787b);
                    b.box_(Mat::STRIP, d, at(u), roof - 0.04, 0.59, 0.016, 0.59, 0xf3fbff);
                }
            }
        } else if !first && !cross {
            b.sweep(Mat::STRIP, a, z, &[P(at(1.64), roof - 0.049), P(at(1.81), roof - 0.049)], 0xfafaff, 1., 3.2);
        }
    };
    let board = |d: f64, x: f64, label: SignKey, w: f64, h: f64| {
        let level = f + 2.58;
        b.box_(Mat::RUBBER, d, x, level, w + 0.068, h + 0.066, 0.14, 0x38393b);
        b.face(label, d - 0.074, x, level, w, h, 0., WHITE, 0.);
        b.face(label, d + 0.074, x, level, w, h, PI, WHITE, 0.);
        for side in [-1., 1.] {
            b.box_(Mat::STEEL, d, x + side * w * 0.39, (roof + level + h / 2.) / 2., 0.037, roof - level - h / 2., 0.037, 0x969698);
        }
    };
    // Static access equipment fitted to the existing stair bay.
    let escalator = |x: f64, d: f64, dir: f64, width: f64| {
        let green = code == 936. || code == 938.;
        let along = |t: f64| d + dir * t;
        let split = code == 926. || code == 934.;
        let (run, rise) = (0.32, 0.17);
        let angle = dir * js::atan(rise / run);
        for side in [-1., 1.] {
            let stairs = split && side < 0.;
            for i in (0..19).map(f64::from) {
                let h = rise * (i + 1.);
                let at = along(i * run);
                let q = x + side * width * 0.25;
                let (material, paint, edge) = if stairs {
                    (Mat::GRANITE, 0xbab9b8, 0xe1ded7)
                } else {
                    (Mat::BASE, 0x26282c, 0x5e6060)
                };
                b.box_(material, at, q, f + h * 0.5, width * 0.5, h, run + 0.002, paint);
                b.box_(Mat::STEEL, at - dir * 0.137, q, f + h, width * 0.5, 0.01, 0.043, edge);
            }
        }
        for q in [x - width / 2., x, x + width / 2.] {
            let length = js::hypot(&[run, rise]) * 14.;
            let middle = along(7. * run);
            let level = f + 7. * rise;
            let (surface, paint) = if green { (Mat::PAINT, 0x168163) } else { (Mat::GLASS, 0xa3babc) };
            b.box_r(Mat::STEEL, middle, q, level + 0.15, 0.127, 0.21, length, 0x747779, 0., angle, 0.);
            b.box_r(surface, middle, q, level + 0.57, 0.082, 0.678, length, paint, 0., angle, 0.);
            b.box_r(Mat::RUBBER, middle, q, level + 0.97, 0.123, 0.079, length, 0x1d2223, 0., angle, 0.);
            b.box_(Mat::STEEL, along(-0.22), q, f + 0.473, 0.122, 0.935, 0.43, 0x919393);
            b.box_(Mat::RUBBER, along(-0.22), q, f + 0.97, 0.126, 0.081, 0.46, 0x1d2223);
            b.box_(Mat::RUBBER, along(-0.453), q, f + 0.68, 0.126, 0.59, 0.071, 0x1d2223);
            b.box_(Mat::LAMP, along(-0.5), q, f + 0.78, 0.068, 0.064, 0.017, 0xffcf57);
        }
        b.box_(Mat::STEEL, along(-0.61), x, f + 0.012, width + 0.12, 0.024, 0.87, 0x858483);
        b.box_(Mat::PAINT, along(6.), x, f + 1.625, width + 0.12, 3.25, 0.21, wall_paint);
        board(along(-0.9), x, labels.exit, width, 0.2 * width);
    };
    let stair = |x: f64, d: f64, dir: f64, width: f64| {
        let rise = 0.158;
        let run = 0.295;
        let count = 20.;
        for i in js::range(0., count) {
            let h = (i + 1.) * rise;
            let t = d + i * run * dir;
            b.box_(Mat::GRANITE, t, x, f + h / 2., width, h, run + 0.003, 0xe4e4de);
            b.box_(Mat::PAINT, t - 0.113 * dir, x, f + h, width, 0.017, 0.052, if i % 6. == 0. { 0xe0b651 } else { 0x626566 });
        }
        let length = count * run;
        let end = d + length * dir;
        for o in [-1., 1.] {
            let xx = x + o * (width / 2. + 0.052);
            b.box_(Mat::PAINT, d + length * 0.5 * dir, xx, (roof + f) / 2., 0.102, roof - f, length + 0.34, wall_paint);
            b.rod(Mat::STEEL, b.coord(d, xx - o * 0.11, f + 0.8), b.coord(end, xx - o * 0.11, f + 0.8 + count * rise), 0.036, 0xe7e2da, 0.);
            b.rod(
                Mat::STRIP,
                b.coord(d, xx - o * 0.06, f + 0.21),
                b.coord(end, xx - o * 0.06, f + 0.21 + count * rise),
                0.012,
                0xffeeda,
                0.,
            );
        }
        let last = end + dir * 0.16;
        b.box_(Mat::PAINT, last, x, (roof + f) / 2., width + 0.204, roof - f, 0.14, wall_paint);
        for dy in [0.14, 0.91, 1.68, 2.45, 3.22] {
            let height = if dy == 0.14 { 0.14 } else { 0.017 };
            for o in [-1., 1.] {
                b.box_(
                    Mat::BASE,
                    d + length * 0.5 * dir,
                    x + o * (width / 2. + 0.106),
                    f + dy - height / 2.,
                    0.014,
                    height,
                    length + 0.341,
                    0x65686c,
                );
            }
            b.box_(Mat::BASE, last, x, f + dy - height / 2., width + 0.218, height, 0.155, 0x65686c);
        }
        b.box_(Mat::STEEL, last + 0.124 * dir, x, f + 1.58, 1.49, 1.49, 0.106, 0x65686c);
        b.face(
            labels.ads[if dir > 0. { 0 } else { 1 }],
            last + 0.184 * dir,
            x,
            f + 1.58,
            1.42,
            1.42,
            if dir > 0. { PI } else { 0. },
            WHITE,
            0.,
        );
        board(d - dir * 0.45, x, labels.exit, width, 0.2 * width);
    };
    for (index, apron) in aprons.iter().enumerate() {
        let &Apron { left, right, fence } = apron;
        let width = right - left;
        let centre = (left + right) / 2.;
        let observed = detail(if index == 0 { 1. } else { -1. });
        let round = observed.round.or(survey.round).unwrap_or(third);
        let cross = observed.lights.or(survey.lights) == Some(Lights::Cross);
        let enamel = if first { 0xe5ecf7 } else { 0xf5f8fa };
        let post_color = observed.post_color.or(survey.post_color).unwrap_or(if round { enamel } else { finish });
        let post = tint(post_color, if round { 3.15 } else { 3.3 });
        let base = observed.base.or(survey.base).unwrap_or(0x484743);
        let base_h = observed.base_height.unwrap_or(0.13);
        let paint = observed.ceiling.or(survey.ceiling);
        let ceiling = paint.map_or_else(|| color(if first { 0x95908b } else { 0xa8a6a2 }), |c| tint(c, 0.6));
        let island = paired || fence == 0.;
        let s = if island { 1. } else { fence };
        let at = |u: f64| if s > 0. { left + u } else { right - u };
        if island || s == 1. {
            door_bay(left, 1., cross);
        }
        if island || s == -1. {
            door_bay(right, -1., cross);
        }
        let light_x = if island { centre } else { at(width - 1.1) };
        // Diffuse reflected light between the ceiling fixtures. Vary it over
        // the panel bays without adding per-fixture point lights to the scene.
        b.sweep_with(
            Mat::LIGHT,
            a,
            z,
            &[P3(left, roof, 0.56), P3(left + 1., roof, 1.24), P3(centre, roof, 0.85), P3(right - 1., roof, 1.24), P3(right, roof, 0.56)],
            ceiling,
            1.,
            0.75,
            Sweep { lum: Some(&|d, _, _| 0.9 - 0.11 * js::cos((d - mid) * PI / 1.5)), ..Sweep::default() },
        );
        for u in js::upto(1.2, width - 0.4, 1.2) {
            b.sweep(Mat::PAINT, a, z, &[P(left + u, roof - 0.009), P(left + u + 0.016, roof - 0.009)], 0x8f9092, 1., 3.2);
        }
        for d in pitches(1.5, 0.) {
            b.box_(Mat::PAINT, d, centre, roof - 0.009, width - 0.1, 0.011, 0.014, 0x8f9092);
        }
        if cross && !third {
            // Transverse pairs clear of the columns and smaller door lights.
            let row = if island { [Some(left + 2.24), Some(right - 2.24)] } else { [Some(at(2.44)), None] };
            for d in pitches(3., 1.5) {
                for x in row.into_iter().flatten() {
                    b.box_(Mat::STEEL, d, x, roof - 0.029, 1.39, 0.048, 0.224, 0x868789);
                    for o in [-1., 1.] {
                        b.box_(Mat::STRIP, d + o * 0.052, x, roof - 0.064, 1.31, 0.032, 0.042, 0xfffef9);
                    }
                }
            }
        } else if !third {
            let r = if first { 0.64 } else { 0.45 };
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(light_x - r, roof), P(light_x - r, roof - 0.119), P(light_x + r, roof - 0.119), P(light_x + r, roof)],
                0x73757a,
                1.,
                3.2,
            );
            for u in [-1., 0., 1.] {
                let x = light_x + u * r * 0.65;
                b.sweep(
                    Mat::LIGHT,
                    a,
                    z,
                    &[P(x - r * 0.309, roof - 0.125), P(x + r * 0.309, roof - 0.125)],
                    if u == 0. { 0xb4c1c9 } else { 0xc2cdd3 },
                    1.,
                    3.2,
                );
                b.sweep(Mat::STRIP, a, z, &[P(x - r * 0.295, roof - 0.13), P(x - r * 0.222, roof - 0.13)], 0xfafaff, 1., 3.2);
            }
            for d in pitches(1.5, 0.) {
                b.box_(Mat::BASE, d, light_x, roof - 0.14, 2. * r, 0.017, 0.017, 0x75797c);
            }
        }
        for d in pitches(4.5, 0.75) {
            let row = if island {
                [Some(left + 2.1), Some(right - 2.1)]
            } else if first {
                [Some(at(1.8)), Some(at(3.03))]
            } else {
                [Some(at(3.42)), None]
            };
            for x in row.into_iter().flatten() {
                for i in (0..4).map(f64::from) {
                    let w = 0.584 - i * 0.118;
                    b.box_(Mat::BASE, d, x, roof - 0.023 - i * 0.014, w, 0.033, w, if i % 2. == 0. { 0xeeeae1 } else { 0x575755 });
                }
            }
        }
        let access = if island { centre } else { at(width - 1.27) };
        for dir in [-1., 1.] {
            let approach = mid + dir * 12.89;
            if code == 926. || code == 928. || code >= 934. {
                escalator(access, mid + dir * 14., dir, if island { 2.64 } else { 2.26 });
            } else {
                stair(access, mid + dir * 14., dir, if island { 2.24 } else { 1.94 });
            }
            let yellow = code == 930. || code == 935. || code == 937.;
            let dest = if code == 915. { 2.12 } else { 1.78 };
            let ends = if island { [left + dest, right - dest] } else { [at(dest), access] };
            b.sweep(
                Mat::BUMPS,
                approach - 0.15,
                approach + 0.15,
                &[P(ends[0], f + 0.013), P(ends[1], f + 0.013)],
                tint(if yellow { 0xf3bd49 } else { 0xfff7ea }, 1.8),
                0.30,
                3.2,
            );
            if yellow {
                let x = if island { centre + 1.67 } else { access };
                let start = mid + dir * 6.5;
                let path = [P(x - 0.15, f + 0.015), P(x + 0.15, f + 0.015)];
                b.sweep(Mat::RIBS, js::min(start, approach), js::max(start, approach), &path, 0xf3bd49, 0.3, 3.2);
            }
        }
        for d in pitches(6., 0.) {
            let t = js::round(js::abs(d - mid));
            let span = if island { width - 2.1 } else { width - 1.28 };
            b.box_(
                Mat::GRANITE,
                d,
                if island { centre } else { at(1.04 + span / 2.) },
                f + 0.004,
                span,
                0.007,
                if first { 0.16 } else { 0.087 },
                0x333338,
            );
            if t >= 13. && t <= 21. {
                continue;
            }
            // The side platforms have service piers against the tiled wall,
            // leaving the path beside the doors clear. Islands have a central row.
            if island || t % 12. == 0. {
                let x = if island { centre } else { at(width - 0.54) };
                let h = roof - f;
                if round {
                    b.pole(Mat::PAINT, d, x, f + h / 2., 0.473, h, post);
                    for dy in [0.14, 0.91, 1.68, 2.45, 3.22] {
                        b.pole(Mat::STEEL, d, x, f + dy, 0.48, 0.022, 0x757677);
                    }
                } else {
                    b.box_(Mat::PAINT, d, x, f + h / 2., 0.92, h, 1.12, post);
                    for dy in [0.82, 1.62, 2.42] {
                        b.box_(Mat::BASE, d, x, f + dy, 0.936, 0.016, 1.14, 0x737477);
                    }
                }
                if round {
                    let finish = if code == 913. { Mat::STEEL } else { Mat::BASE };
                    b.pole(finish, d, x, f + base_h / 2., 0.486, base_h, base);
                } else {
                    b.box_(Mat::BASE, d, x, f + base_h / 2., 0.974, base_h, 1.16, base);
                }
                if code == 913. {
                    b.pole(Mat::STEEL, d, x, roof - 0.413, 0.486, 0.094, 0xbab9b5);
                }
                b.face(Mat::SHADOW, d, x, f + 0.027, 2., 2., 0., WHITE, -HALF);
                if code == 913. || code == 930. {
                    let beam = observed.beam.or(survey.beam).map_or(wall_paint, |c| tint(c, 3.3));
                    b.box_(Mat::PAINT, d, centre, roof - 0.18, width - 0.68, 0.36, 1.28, beam);
                    if code == 913. {
                        for o in [-1., 1.] {
                            b.box_(Mat::STRIP, d + o * 0.645, centre, roof - 0.18, width - 0.72, 0.072, 0.014, 0xfefdf1);
                        }
                    }
                    b.box_(Mat::STEEL, d, centre, roof - 0.365, width - 0.68, 0.016, 1.29, 0x818181);
                }
                if code == 932. && t % 12. == 0. {
                    b.pole(Mat::GRANITE, d, x, f + 0.064, 0.98, 0.128, base);
                    b.pole(Mat::PAINT, d, x, f + 0.143, 1.02, 0.03, 0x9d9c97);
                }
                if code == 905. && t % 24. == 0. {
                    b.pole(Mat::RED, d + 0.63, x, f + 0.288, 0.115, 0.5, 0xc22326);
                    b.pole(Mat::STEEL, d + 0.63, x, f + 0.58, 0.035, 0.09, 0x59595c);
                    b.box_(Mat::RUBBER, d + 0.63, x, f + 0.643, 0.19, 0.047, 0.043, 0x2a2a2c);
                }
                if let Some(band) = observed.band.or(survey.band) {
                    if round {
                        b.pole(Mat::PAINT, d, x, f + 2.07, 0.48, 0.21, band);
                    } else {
                        b.box_(Mat::PAINT, d, x, f + 2.07, 0.932, 0.21, 1.13, band);
                    }
                }
                for o in [-1., 1.].into_iter().filter(|o| island || *o == -s) {
                    if code == 913. {
                        b.box_(Mat::BASE, d, x + o * 0.481, f + 1.54, 0.017, 0.51, 1.023, 0x504d47);
                        b.face(labels.name_for(o > 0.), d, x + o * 0.494, f + 1.54, 1., 0.5, o * HALF, WHITE, 0.);
                        continue;
                    }
                    b.box_(Mat::STEEL, d, x + o * 0.504, f + 1.54, 0.052, 0.7, 0.54, 0x797b7e);
                    b.face(labels.pole, d, x + o * 0.534, f + 1.54, 0.5, 0.667, o * HALF, WHITE, 0.);
                }
            }
            if t == 6. || t == 42. {
                if island && (code == 905. || code == 913. || code == 920.) {
                    let spacing: &[f64] = if code == 905. { &[0.] } else { &[-0.53, 0.53] };
                    for &offset in spacing {
                        let x = centre + offset;
                        for o in [-1., 1.] {
                            let q = d - (d - mid).signum() * 3. + o * 0.882;
                            b.box_(Mat::BASE, q, x, f + 0.21, 0.522, 0.42, 1.74, if code == 905. { 0xa4978d } else { 0x544b47 });
                            let seat = observed.bench.unwrap_or(0xd4a25a);
                            if code == 913. {
                                for i in (-2..=2).map(f64::from) {
                                    b.box_(Mat::PAINT, q, x + i * 0.107, f + 0.447, 0.101, 0.054, 1.744, tint(seat, 1.68));
                                }
                                for k in [-1., 1.] {
                                    b.box_(Mat::STEEL, q + 0.861 * k, x, f + 0.217, 0.538, 0.433, 0.02, 0x524c48);
                                }
                            } else {
                                b.box_(Mat::PAINT, q, x, f + 0.447, 0.533, 0.054, 1.744, seat);
                            }
                            for h in [0.19, 0.24, 0.29] {
                                for side in [-1., 1.] {
                                    b.box_(Mat::RUBBER, q, x + 0.262 * side, f + h, 0.006, 0.011, 1.67, 0x3e3937);
                                }
                            }
                        }
                    }
                } else if island {
                    for o in [-1., 1.] {
                        bench(d + 3., centre + o * 0.31, -o);
                    }
                } else if code == 929. {
                    let x = at(width - 0.49);
                    for offset in [-0.62, 0., 0.62] {
                        b.box_(Mat::PAINT, d + offset, x, f + 0.42, 0.45, 0.074, 0.536, 0x96765c);
                        for o in [-1., 1.] {
                            let q = d + offset + o * 0.273;
                            b.box_(Mat::STEEL, q, x, f + 0.57, 0.47, 0.046, 0.034, 0xc5c7c6);
                            for k in [-1., 1.] {
                                b.box_(Mat::STEEL, q, x + k * 0.21, f + 0.28, 0.043, 0.56, 0.034, 0xc5c7c6);
                            }
                        }
                    }
                } else if code == 906. || code == 910. || code == 911. {
                    let x = at(width - 0.36);
                    b.box_(Mat::STEEL, d, x, f + 0.22, 0.58, 0.44, 3.45, 0x97989a);
                    b.box_(Mat::BASE, d, x, f + 0.452, 0.59, 0.032, 3.47, 0xb6b5b3);
                } else {
                    bench(d, at(width - 0.49), s);
                }
            }
        }
        let local = if index == 0 { left } else { right };
        let express = if index == 0 { right } else { left };
        let local_sign = if index == 0 { labels.nine_local_platform } else { labels.nine_far_local_platform };
        let express_sign = if index == 0 { labels.nine_express_platform } else { labels.nine_far_express_platform };
        for d in pitches(24., 3.) {
            if paired {
                let inward = if index == 0 { 1. } else { -1. };
                board(d, local + inward * 1.84, local_sign.unwrap_or(labels.platform), 2.48, 0.444);
                board(d, express - inward * 1.84, express_sign.unwrap_or(labels.platform), 2.48, 0.444);
                board(d, centre, labels.exit, 2.12, 0.42);
            } else {
                let reverse = if index == 1 { labels.far_platform } else { Some(labels.platform) };
                if let Some(reverse) = reverse {
                    board(d, at(1.77), reverse, 2.36, 0.43);
                }
                board(d, at(4.09), labels.exit, 2.12, 0.43);
                if let Some(far) = labels.far_platform.filter(|_| island) {
                    board(d, right - 1.77, far, 2.36, 0.43);
                }
            }
        }
        for d in pitches(30., -7.5) {
            let x = if paired && st.siding.as_deref() == Some("inner") { right - 1.92 } else { at(1.92) };
            if index == 0 {
                board(d, x, labels.led, 2.36, 0.665);
            }
        }
        chains(b, st, apron, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::Network;
    use crate::material::Surfaces;
    use crate::oracle::{check, course, line, model, web};
    use crate::scene::signs::{paint_shown, signs, Sheet};
    use std::sync::Arc;

    #[test]
    fn same_as_web() {
        let net: Network = web("scene/network")["all"]["input"].list().iter().map(|l| Arc::new(line(l))).collect();
        check("scene/nine-station", |_, input| {
            let kit = Surfaces::open();
            let c = course(input);
            let st = &c.stations[input["station"].num() as usize];
            let mut sheets = vec![];
            let labels = signs(&kit, &c, st, &net, Box::new(|_| ()), Some(&mut sheets));
            // The pictures are compared in signs.rs. Here only the names count.
            let map = kit.material(Mat::SHADOW).map.clone().unwrap();
            for sheet in &sheets {
                let key = kit.sign(sheet.name(), &map, sheet.brightness);
                kit.edit(key, false, |m| m.side = crate::material::Side::Front);
            }
            let aprons: Vec<_> =
                input["aprons"].list().iter().map(|v| v.nums()).map(|v| Apron { left: v[0], right: v[1], fence: v[2] }).collect();
            let b = Batch::new(&c, &kit, "nine");
            let v = input["at"].nums();
            let bench = |d, x, s| b.box_(Mat::STEEL, d, x, s, 1., 2., 3., WHITE);
            nine_station(&b, st, &aprons, &labels, v[0], v[1], v[2], v[3], v[4], v[5], &bench);
            check_shown(&b, &sheets, &kit);
            model(&b.finish(), &kit)
        });
    }
    /// What `paint_shown` leaves out is on no surface, and `finish` finds the rest.
    fn check_shown(b: &Batch, sheets: &[Sheet], named: &Surfaces) {
        let kit = Surfaces::default();
        paint_shown(&kit, sheets, &[b]);
        let names: Vec<_> = sheets.iter().filter(|s| kit.has(s.key)).map(Sheet::name).collect();
        assert!(!names.is_empty() && names.len() < sheets.len(), "{names:?}");
        named.remove(&sheets.iter().filter(|s| !kit.has(s.key)).map(|s| s.key).collect::<Vec<_>>());
    }
}
