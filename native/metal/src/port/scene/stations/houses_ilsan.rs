//! src/scene/stations/houses-ilsan.ts
use super::house_parts::*;
use super::houses_plaza::{doors, drum};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::signs::Signs;

// Station buildings on the Gyeongui side beyond Haengsin: Neunggok, Goksan,
// Baengma, Pungsan, Ilsan and Munsan. Fronts follow the photographs
// in docs/seoul-station-survey.md. Widths and heights are read off doors, so
// they are estimates, as are the depths and the ends.
const BLUE: u32 = 0x2357a5;
const WINDOW: u32 = 0x4c6468;
const GREEN: u32 = 0x4f948b;
// Rows of openings, each split into panes, on a wall facing the square.
#[allow(clippy::too_many_arguments)]
fn panes(s: &Site, u: f64, v: f64, along: f64, y: f64, high: f64, n: f64, w: f64, color: u32) {
    for i in js::range(0., n) {
        let x = u + along * ((i + 0.5) / n - 0.5);
        s.box_(Mat::PAINT, x, v, y, w, 0.1, high, color);
        for k in js::through(-1., 1., 2.) {
            s.box_(Mat::STEEL, x + k * w / 6., v + js::sign(v) * 0.07, y, 0.06, 0.06, high, 0xd8dddc);
        }
        s.box_(Mat::STEEL, x, v + js::sign(v) * 0.07, y - high * 0.14, w, 0.06, 0.06, 0xd8dddc);
    }
}
fn steps(s: &Site, u: f64, v: f64, along: f64, floor: f64) {
    let n = js::round(floor / 0.16);
    for i in js::range(0., n) {
        let y = floor - 0.16 * i;
        s.box_(
            Mat::BASE,
            u,
            v + 0.34 * (i + 0.5),
            y / 2. - 0.4,
            along,
            0.36,
            y + 0.8,
            if i % 2. != 0. { 0xbdb8ac } else { 0xcbc6ba },
        );
    }
}
/// Neunggok: a five-storey white front, a glazed middle under a lens-shaped
/// name board, and a curved porch on slender posts.
pub fn neunggok(s: &Site, labels: &Signs) {
    let front = 8.;
    let floor = 0.8;
    for (o, along) in [(-1., 34.), (1., 30.)] {
        let u = o * (8. + along / 2.);
        s.box_(Mat::BASE, u, 0., 7.6, along, 2. * front - 1.6, 17., WHITE);
        joints(s, u, front - 0.76, along, 0.4, 16., 1.6);
        for y in [2.4, 5.9, 9.1, 12.1] {
            panes(s, u, front - 0.74, along - 1.4, y, 1.7, 9., 1.75, WINDOW);
        }
        s.box_(Mat::BASE, u, 0.4, 16.3, along + 0.6, 2. * front, 0.5, 0x8d9294);
    }
    s.box_(Mat::BASE, 0., 0., 8.7, 16.4, 2. * front, 19.2, 0xe3e6e6);
    glazed(s, -1.6, front + 0.04, 11.4, 5., 14.2, 1.4, 0x8c8266);
    s.box_(Mat::BASE, 6., front - 0.4, 9.4, 2., 1.6, 19., WHITE);
    // Leaning roof line that carries on over the left wing.
    s.quad(
        0x9aa0a2,
        &[
            [-20., front + 1.2, 16.6],
            [9., front + 1.2, 19.2],
            [9., -front, 19.2],
            [-20., -front, 16.6],
        ],
    );
    s.quad(
        0x7d8386,
        &[
            [-20., front + 1.2, 16.1],
            [9., front + 1.2, 18.6],
            [9., front + 1.2, 19.2],
            [-20., front + 1.2, 16.6],
        ],
    );
    // Name board, pointed at both ends.
    let n = 10.;
    let lens = |k: f64| 1.35 * js::sqrt(js::max(0., 1. - js::pow((2. * k / n - 1.), 2.)));
    for k in js::range(0., n) {
        let u = -9.6 + 17. * k / n;
        let w = -9.6 + 17. * (k + 1.) / n;
        s.quad(
            0xeceeee,
            &[
                [u, front + 1.1, 15.2 - lens(k)],
                [w, front + 1.1, 15.2 - lens(k + 1.)],
                [w, front + 1.1, 15.2 + lens(k + 1.)],
                [u, front + 1.1, 15.2 + lens(k)],
            ],
        );
        for o in [-1., 1.] {
            s.quad(
                0x8c9294,
                &[
                    [u, front + 1.1, 15.2 + o * lens(k)],
                    [w, front + 1.1, 15.2 + o * lens(k + 1.)],
                    [w, front - 0.2, 15.2 + o * lens(k + 1.)],
                    [u, front - 0.2, 15.2 + o * lens(k)],
                ],
            );
        }
    }
    // Porch: a lens that is thick towards the road and thin at the wall. Its
    // left end is a round nose that climbs away from the wall, and the front
    // edge falls from there to a point on the right (41493, 25932).
    let m = 12.;
    let (l, r, out) = (-14., 8., front + 9.2);
    let low = |k: f64| {
        let t = k / m;
        [l + (r - l) * t, out - 1.6 * t * t, 7.3 - 1.5 * t]
    };
    let high = |k: f64| {
        let ([u, v, y], t) = (low(k), k / m);
        [u, v - 0.35, y + 0.42 * (1. - t) + 3.9 * t * (1. - t)]
    };
    let wall = |k: f64, y: f64| [l + (r - l) * k / m, front, y];
    for k in js::range(0., m) {
        let (e, f, g, h) = (low(k), low(k + 1.), high(k + 1.), high(k));
        s.quad(0xb9bec0, &[e, f, g, h]);
        s.quad(0xa9aeb0, &[h, g, wall(k + 1., 6.2), wall(k, 6.2)]);
        s.quad(0x99775a, &[e, f, wall(k + 1., 5.4), wall(k, 5.4)]);
        // Joints of the sheets on the front edge.
        s.rod([e[0], e[1] + 0.02, e[2]], [h[0], h[1] + 0.02, h[2]], 0.015, 0x8b9092);
    }
    s.rod([l, front, 5.8], [l, out - 0.1, 7.5], 0.42, 0xb0b5b7);
    for (u, v, to) in [(-8.5, front + 8., -8.3), (6.6, front + 7.6, 3.8)] {
        s.rod([u, v, -0.4], [to, v - 0.7, 6.5 - 0.08 * to], 0.2, 0xd9dbd8);
    }
    s.box_(Mat::BASE, -3., front + 4., floor / 2. - 0.4, 25., 8., floor + 0.8, 0xbab5a9);
    steps(s, -3., front + 8., 25., floor);
    s.box_(Mat::RUBBER, -3., front + 0.1, 2.9, 12., 0.14, 4.2, 0x2c3437);
    for u in [-7., 1.] {
        s.box_(Mat::BASE, u, front + 0.4, 2.9, 0.7, 0.7, 4.4, 0xc77f45);
    }
    s.band(-3., front + 0.5, 4.5, 11., 0.16, 0.6, BLUE);
    s.sign(labels.exterior, -1.1, front + 1.2, 15.3, 12., 2.4);
}
/// Goksan: a stone block with a green glass upper floor and a round corner.
pub fn goksan(s: &Site, labels: &Signs) {
    let front = 7.;
    let half = 15.;
    let stone = 0xc9bda5;
    let cu = -half + 1.;
    let cv = front - 1.6;
    s.box_(Mat::BASE, 0., 0., 5.6, 2. * half, 2. * front, 12.8, stone);
    joints(s, 1., front + 0.02, 2. * half - 2., 0.2, 5.6, 0.95);
    s.box_(Mat::PAINT, 0., front + 0.03, 8.4, 2. * half - 1.6, 0.1, 5., GREEN);
    for o in [-1., 1.] {
        s.box_(Mat::PAINT, o * (half + 0.03), 0., 8.4, 0.1, 2. * front - 1.4, 5., GREEN);
        for v in js::upto(-front + 0.8, front, 1.5) {
            s.box_(Mat::STEEL, o * (half + 0.1), v, 8.4, 0.08, 0.09, 5., 0xb8d0c4);
        }
    }
    for i in js::range_to(0., 19.) {
        s.box_(
            Mat::STEEL,
            -half + 0.8 + (2. * half - 1.6) * i / 19.,
            front + 0.1,
            8.4,
            0.09,
            0.1,
            5.,
            0xb8d0c4,
        );
    }
    s.box_(Mat::STEEL, 0., front + 0.1, 10., 2. * half - 1.6, 0.08, 0.07, 0xb8d0c4);
    s.box_(Mat::PAINT, 6., front + 0.04, 3.6, 2.6, 0.06, 0.5, 0x4e5a58);
    s.box_(Mat::BASE, 9., -2., 12.6, 5., 4., 2.4, stone);
    // Yellow panels stand between the panes.
    for u in [-8.6, -2.2, 4.2, 10.6] {
        s.box_(Mat::PAINT, u, front + 0.07, 8.4, 0.9, 0.1, 5., 0xc4ad6a);
    }
    // The round corner stands on posts over the entrance. Its wall is whole
    // towards the road and opens on a half-round balcony beside the glass,
    // under a ring that is open to the sky.
    let (r, clad) = (4., 0xc6c0b2);
    let wall = |from: f64, to: f64, lo: f64, hi: f64, r: f64, w: f64, color: u32| drum(s, cu, cv, r, from, to, lo, hi, 24., &|_| color, w);
    let open = 0.25;
    wall(-PI, PI, 4.6, 7.4, r, r, clad);
    wall(-PI, open, 7.4, 11.2, r, r, clad);
    wall(-PI, PI, 11.2, 12.6, r, r, clad);
    wall(-PI, PI, 4.6, 4.6, r, 0., 0x9c9586);
    wall(-PI, PI, 12.6, 12.6, r, r - 0.7, 0xd2ccbe);
    // Inner faces, seen through the opening and from above.
    wall(PI, -PI, 11.2, 12.6, r - 0.7, r - 0.7, 0xaaa497);
    wall(PI, -PI, 11.2, 11.2, r, r - 0.7, 0x9c9586);
    wall(open, -PI, 7.4, 11.2, r - 0.3, r - 0.3, 0xaaa497);
    wall(-PI, PI, 6.4, 6.4, r - 0.3, 0., 0x8f8a7e);
    wall(PI, open, 6.4, 7.4, r - 0.3, r - 0.3, 0xaaa497);
    wall(open, PI, 7.4, 7.4, r, r - 0.3, 0xd2ccbe);
    for y in [5.5, 6.5, 8.4, 9.4, 10.4] {
        wall(-PI, if y < 7.4 { PI } else { open }, y, y + 0.035, r + 0.02, r + 0.02, 0xa39d90);
    }
    for t in [-0.95, -0.35] {
        drum(s, cu, cv, r + 0.03, t, t + 0.2, 8.5, 9.7, 2., &|_| 0x3d5456, r + 0.03);
    }
    for t in [-1.2, 0.] {
        let (u, v) = (cu + 3.2 * js::sin(t), cv + 3.2 * js::cos(t));
        s.rod([u, v, -0.4], [u, v, 4.7], 0.42, 0xb3ab9b);
    }
    doors(s, cu + 2.8, front + 0.08, 5., 2.9, 4.);
    s.band(cu + 1.2, cv + 3.7, 4.1, 5.6, 0.3, 0.6, BLUE);
    for i in js::range(0., 3.) {
        s.rod([-3. + 1.7 * i, front + 6., 0.], [-3. + 1.7 * i, front + 6., 9.4], 0.07, 0xdadcdb);
    }
    s.box_(Mat::BASE, -1.3, front + 6., 0.2, 5.4, 1.2, 0.5, 0xb5b2a9);
    for u in [-7., -3.4, 0.2] {
        s.box_(Mat::STEEL, u, front - 0.6, 12.6, 0.08, 0.08, 1.6, 0x7e8486);
    }
    s.sign(labels.exterior, -3.4, front - 0.4, 13.6, 12., 2.4);
}
/// Baengma: a long, slightly bowed white front between green glass towers.
pub fn baengma(s: &Site, labels: &Signs) {
    let half = 45.;
    let bow = |u: f64| 8. - 3.2 * js::pow((u / half), 2.);
    let n = 18.;
    for i in js::range(0., n) {
        let u = half * (2. * i / n - 1.);
        let w = half * (2. * (i + 1.) / n - 1.);
        let mid = (u + w) / 2.;
        let v = bow(mid);
        let along = w - u;
        s.box_(Mat::BASE, mid, v / 2. - 3.5, 6.1, along + 0.02, v + 7., 13.4, WHITE);
        for (y, h) in [(2.3, 3.2), (6.9, 1.5), (10., 1.4)] {
            s.box_(
                Mat::PAINT,
                mid,
                v + 0.04,
                y,
                along - 0.9,
                0.1,
                h,
                if y < 3. { 0x2f3d3f } else { 0x5b7f7a },
            );
            for k in [-0.25, 0., 0.25] {
                s.box_(Mat::STEEL, mid + k * (along - 0.9), v + 0.11, y, 0.07, 0.07, h, 0xd9dedc);
            }
            s.box_(Mat::STEEL, mid, v + 0.11, y, along - 0.9, 0.07, 0.07, 0xd9dedc);
        }
        for y in [4.5, 5.5, 8.4, 11.4] {
            s.box_(Mat::BASE, mid, v + 0.03, y, along, 0.04, 0.04, 0xadb3b2);
        }
        s.box_(Mat::BASE, mid, v + 0.12, 12.5, along + 0.02, 0.5, 0.7, 0xdfe2e1);
    }
    for u in [-38., -13., 16., 41.] {
        let v = bow(u) + 0.7;
        let high = if u == 16. { 17.4 } else { 16. };
        s.box_(Mat::PAINT, u, v - 1.6, high / 2. - 0.4, 3.6, 4.4, high + 0.8, GREEN);
        for k in [-1.8, -0.6, 0.6, 1.8] {
            s.box_(Mat::STEEL, u + k, v + 0.64, high / 2., 0.08, 0.08, high, 0xaed2c9);
        }
        for y in js::upto(1.4, high, 1.35) {
            s.box_(Mat::STEEL, u, v + 0.64, y, 3.6, 0.08, 0.07, 0xaed2c9);
        }
    }
    // Low bronze canopy along the doors, at the head of the steps.
    if !super::kcw_goyang::baengma_porch(s, bow(0.)) {
        s.box_(Mat::BASE, 1., bow(0.) + 2., 3.9, 40., 4., 0.26, 0x6f5b4a);
        for u in js::through(-17., 19., 6.) {
            s.box_(Mat::BASE, u, bow(0.) + 3.6, 1.7, 0.24, 0.24, 4.4, 0x7d6a58);
        }
        s.band(1., bow(0.) + 4.04, 3.9, 7., 0.08, 0.5, BLUE);
    }
    for i in js::range(0., 5.) {
        s.box_(
            Mat::BASE,
            1.,
            bow(0.) + 5. + 0.5 * i,
            0.32 - 0.1 * i,
            64.,
            0.5,
            0.2,
            if i % 2. != 0. { 0xa86a52 } else { 0xb5785f },
        );
    }
    for u in [-5., -1.6, 1.6, 5.] {
        s.box_(Mat::STEEL, 1.5 + u, bow(0.) - 0.4, 13.4, 0.09, 0.09, 1.4, 0x7e8486);
    }
    s.sign(labels.exterior, 1.5, bow(0.) - 0.2, 15., 15.6, 3.12);
}
/// Pungsan: an oval glass hall under a long bronze canopy that lifts at one
/// end and folds down into the pier with the name at the other.
pub fn pungsan(s: &Site, labels: &Signs) {
    let n = 20.;
    let ring = |k: f64, r: f64, y: f64| {
        let t = 2. * PI * k / n;
        [-3. + 19. * r * js::sin(t), -1. + 7.5 * r * js::cos(t), y]
    };
    let wall = |r: f64, lo: f64, w: f64, hi: f64, color: &dyn Fn(f64) -> u32| {
        for k in js::range(0., n) {
            s.quad(color(k), &[ring(k, r, lo), ring(k + 1., r, lo), ring(k + 1., w, hi), ring(k, w, hi)]);
        }
    };
    let metal = 0x857a70;
    let under = 0xa59a8e;
    wall(1., -0.6, 1., 6.6, &|k| if k % 2. != 0. { 0x4e6c70 } else { 0x5b7b7f });
    wall(1.05, 6.6, 1.05, 7.7, &|_| 0xb9b6ae);
    wall(1.05, 7.7, 0., 8., &|_| 0xa9a7a0);
    for k in js::range(0., n) {
        s.rod(ring(k, 1.005, 0.), ring(k, 1.005, 6.6), 0.06, 0xd4dad8);
    }
    for y in [2.3, 4.5] {
        for k in js::range(0., n) {
            s.rod(ring(k, 1.005, y), ring(k + 1., 1.005, y), 0.045, 0xd4dad8);
        }
    }
    // Heights of the blade from its raised tip to the pier.
    let blade = [(-27., 12.6), (-20., 9.9), (-13., 8.1), (-5., 6.9), (4., 6.3), (13., 6.1), (19., 6.2)];
    for (i, pair) in blade.windows(2).enumerate() {
        let [(u, y), (w, h)] = [pair[0], pair[1]];
        let i = (i + 1) as f64;
        let a = 9. + (i - 1.) * 0.35;
        let b = 9. + i * 0.35;
        let t = if i == 1. { 0.12 } else { 0.8 };
        s.quad(
            metal,
            &[
                [u, a, y + t],
                [w, b, h + 0.8],
                [w, b + 6.4, h + 0.8],
                [u, a + (if i == 1. { 1.2 } else { 6.4 }), y + t],
            ],
        );
        s.quad(
            under,
            &[[u, a, y], [w, b, h], [w, b + 6.4, h], [u, a + (if i == 1. { 1.2 } else { 6.4 }), y]],
        );
        s.quad(
            0x6f655c,
            &[
                [u, a + (if i == 1. { 1.2 } else { 6.4 }), y],
                [w, b + 6.4, h],
                [w, b + 6.4, h + 0.8],
                [u, a + (if i == 1. { 1.2 } else { 6.4 }), y + t],
            ],
        );
        s.quad(0x6f655c, &[[u, a, y], [w, b, h], [w, b, h + 0.8], [u, a, y + t]]);
    }
    s.box_(Mat::BASE, 22., 13., 5.2, 6., 4.4, 11.6, 0x978c81);
    s.quad(metal, &[[19., 11., 11.], [25., 11., 11.], [4., 5., 9.2], [0., 5., 9.2]]);
    s.quad(under, &[[19., 11., 10.4], [25., 11., 10.4], [4., 5., 8.6], [0., 5., 8.6]]);
    for (u, k) in [(-12., -4.), (-2., 5.), (8., -4.), (15., 4.)] {
        s.rod([u, 13.4, -0.4], [u + k, 12.6, 7.], 0.3, 0x8d8175);
    }
    s.band(2., 14.9, 5.7, 7., 0.12, 0.6, BLUE);
    doors(s, 2., 7.2, 8., 3., 6.);
    for i in js::range(0., 3.) {
        s.rod([-10. + 2.6 * i, 20., 0.], [-10. + 2.6 * i, 20., 9.6], 0.06, 0xdadcdb);
    }
    s.sign(labels.exterior, 22., 15.3, 12.9, 11., 2.2);
}
/// Ilsan: white wings on either side of a tall porch at the head of steps.
pub fn ilsan(s: &Site, labels: &Signs) {
    let front = 7.;
    let floor = 1.9;
    let hood = 0xa3a8ab;
    for (u, along) in [(-19., 20.), (16., 18.)] {
        s.box_(Mat::BASE, u, -0.6, 6.1, along, 2. * front - 1.2, 13.4, WHITE);
        joints(s, u, front - 1.16, along, 0.4, 12.6, 1.5);
        for y in [2.6, 6.4, 10.2] {
            panes(s, u, front - 1.14, along - 2., y, 1.5, if y == 10.2 { 6. } else { 4. }, 1.6, WINDOW);
        }
        s.box_(Mat::BASE, u, -0.6, 12.7, along + 0.5, 2. * front - 0.8, 0.35, 0xb5babb);
    }
    // Tower with the name, set back from the porch.
    s.box_(Mat::BASE, -1., -0.6, 7.6, 16., 2. * front, 16.4, 0xe6e8e7);
    glazed(s, -6.4, front + 0.44, 2.6, 3.6, 13.4, 1.3, 0x7f9ea0);
    s.box_(Mat::BASE, 2., front + 0.8, 13.6, 9.6, 2.4, 0.5, hood);
    for u in [-3.4, 2., 7.4] {
        s.box_(Mat::BASE, u, front + 3.4, 4.6, 1.3, 1.3, 10., 0xdedfdc);
    }
    glazed(s, -0.7, front + 3.3, 4., floor, 8.6, 1.3, 0x7b9a96);
    // Hood splaying outward from the posts, then the glass awning below it.
    let eave = [
        [-6.6, front + 0.4, 11.4],
        [-6.6, front + 7.6, 11.4],
        [10.6, front + 7.6, 11.4],
        [10.6, front + 0.4, 11.4],
    ];
    let sill = [
        [-4.4, front + 0.4, 9.4],
        [-4.4, front + 4.8, 9.4],
        [8.4, front + 4.8, 9.4],
        [8.4, front + 0.4, 9.4],
    ];
    for i in 1..4 {
        s.quad(if i == 2 { 0x8f9598 } else { 0x9ca2a4 }, &[sill[i - 1], sill[i], eave[i], eave[i - 1]]);
    }
    s.quad(0xb7bcbd, &[eave[0], eave[1], eave[2], eave[3]]);
    s.quad(0xc2c5c4, &[sill[0], sill[1], sill[2], sill[3]]);
    s.quad(
        0x86a59d,
        &[
            [2., front + 4.2, 6.6],
            [13., front + 4.2, 6.6],
            [13., front + 8.6, 6.],
            [2., front + 8.6, 6.],
        ],
    );
    for u in js::through(2., 13., 1.8) {
        s.rod([u, front + 4.2, 6.5], [u, front + 8.6, 5.9], 0.07, 0xaeb6b4);
    }
    for u in [3., 12.] {
        s.rod([u, front + 8., -0.4], [u, front + 8., 6.], 0.13, 0xc9cccb);
    }
    s.box_(Mat::RUBBER, 3.4, front + 0.44, floor + 1.7, 11., 0.12, 3.4, 0x2d383b);
    s.band(4., front + 1.1, floor + 3.7, 8.6, 0.14, 0.55, BLUE);
    s.box_(Mat::BASE, 2., front + 4., floor / 2. - 0.4, 22., 8., floor + 0.8, 0xc3beb2);
    steps(s, 4., front + 8., 15., floor);
    s.box_(Mat::BASE, -10., front + 9., 0.7, 10., 4., 2.2, 0xa69c8c);
    for i in js::range(0., 3.) {
        s.rod([17. + 1.4 * i, front + 10., 0.], [17. + 1.4 * i, front + 10., 10.], 0.06, 0xdadcdb);
    }
    for u in [-5., -1., 3.] {
        s.box_(Mat::STEEL, u, front - 0.6, 16.3, 0.08, 0.08, 1.2, 0x7e8486);
    }
    s.sign(labels.exterior, -1., front - 0.4, 17.7, 13., 2.6);
}
/// Munsan: four white storeys and a corner tower under a dark red ring.
pub fn munsan(s: &Site, labels: &Signs) {
    let front = 9.;
    s.box_(Mat::BASE, 13., -1., 7.5, 28., 2. * front - 2., 16.6, WHITE);
    joints(s, 13., front - 0.98, 28., 0.4, 15.4, 1.5);
    for y in [2.6, 6.2, 9.8, 13.2] {
        panes(s, 14., front - 0.96, 25., y, 1.7, 4., 4.6, 0x33504e);
    }
    s.box_(Mat::BASE, 13., -1., 15.9, 28.4, 2. * front - 1.6, 0.4, 0xd2d5d4);
    s.box_(Mat::BASE, -19., -1., 6., 20., 2. * front - 2., 13.6, WHITE);
    joints(s, -19., front - 0.98, 20., 0.4, 12.4, 1.5);
    for y in [2.6, 6.4] {
        panes(s, -19., front - 0.96, 18., y, 1.3, 4., 2.2, 0x33504e);
    }
    // The wall towards the tracks is panelled as well, with strips of windows
    // (25600, 31403). Their number and height are estimates.
    let rear = -front - 0.02;
    joints(s, 13., rear, 28., 0.4, 15.4, 1.5);
    joints(s, -19., rear, 20., 0.4, 12.4, 1.5);
    for y in [6.2, 9.8, 13.2] {
        panes(s, 13., rear - 0.04, 24., y, 1.6, 4., 4.4, 0x33504e);
    }
    for y in [6.4, 10.2] {
        panes(s, -19., rear - 0.04, 17., y, 1.4, 4., 3.6, 0x33504e);
    }
    // Glass that thins out along the falling eaves.
    s.quad(
        GREEN,
        &[
            [-28.5, front - 0.9, 7.6],
            [-9., front - 0.9, 9.6],
            [-9., front - 0.9, 12.],
            [-28.5, front - 0.9, 12.],
        ],
    );
    for u in js::upto(-28., -9., 2.2) {
        s.rod([u, front - 0.84, 7.7 + (u + 28.5) / 9.8], [u, front - 0.84, 12.], 0.05, 0xc7dad4);
    }
    // Corner tower.
    s.box_(Mat::BASE, -5., 0., 9.6, 9., 2. * front, 20.8, 0xeceeec);
    joints(s, -5., front + 0.02, 9., 0.4, 19.6, 1.5);
    glazed(s, -5., front + 0.05, 3.4, 3.6, 14.4, 1.15, 0x3f706a);
    let red = 0x7c2c2a;
    let cu = -5.;
    let cv = 2.;
    drum(s, cu, cv, 4.4, -PI, PI, 22.4, 23.3, 18., &|_| red, 4.8);
    drum(s, cu, cv, 4.4, -PI, PI, 22.4, 22.4, 18., &|_| 0x632220, 0.);
    drum(s, cu, cv, 4.8, -PI, PI, 23.3, 23.3, 18., &|_| 0x8c3a36, 2.4);
    drum(
        s,
        cu,
        cv,
        3.4,
        -PI,
        PI,
        20.,
        22.4,
        18.,
        &|k| if k % 2. != 0. { 0x4c2422 } else { 0x6e2a28 },
        3.4,
    );
    s.box_(Mat::RUBBER, -4., front + 0.1, 1.7, 7., 0.12, 3.4, 0x2f3d3f);
    s.band(-4., front + 0.7, 3.7, 8., 1.2, 0.5, BLUE);
    s.sign(labels.exterior, -5., front + 0.3, 17.4, 11., 2.2);
}
