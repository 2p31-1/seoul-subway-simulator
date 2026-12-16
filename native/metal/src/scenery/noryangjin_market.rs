//! World-fixed market and former market grounds, from seoul-landmarks.ts
//! and noryangjin-market.ts. The six running tracks share this site.
use super::{CAST, LIT, Land, Mesh, Route, Vec3, WINDOW};
use crate::fonts::{Weight, lettering};

struct Site {
    origin: Vec3,
    u: Vec3,
    v: Vec3,
}

impl Site {
    fn new(origin: Vec3, slope: f32) -> Self {
        let u = Vec3::new(1., 0., -slope).normalize();
        Self {
            origin,
            u,
            v: u.cross(Vec3::Y),
        }
    }

    fn at(&self, [u, h, v]: [f32; 3]) -> Vec3 {
        self.origin + self.u * u + Vec3::Y * h + self.v * v
    }

    fn block(&self, m: &mut Mesh, p: [f32; 3], size: [f32; 3], color: u32) {
        m.cuboid(self.at(p), self.u, Vec3::Y, self.v, size.into(), color);
    }

    fn rim(&self, m: &mut Mesh, a: [f32; 2], b: [f32; 2], v: f32, depth: f32) {
        let p = self.at([a[0], a[1], v]);
        let q = self.at([b[0], b[1], v]);
        let along = (q - p).normalize();
        m.cuboid(
            (p + q) * 0.5,
            along,
            self.v.cross(along),
            self.v,
            Vec3::new(p.distance(q) + 0.6, 1.28, depth),
            WHITE,
        );
    }
}

const WHITE: u32 = 0xe0e1dc;
const SLATE: u32 = 0x35464e;

// OSM 606419988 exceeds the atlas extractor's length limit. Southwest
// corner, stepped parking decks, loading bays and open roof terrace:
// https://www.spacea.com/renew/works_detail.html?idx=645
fn market(m: &mut Mesh, ground: f32) {
    let site = Site::new(Vec3::new(-3693.6, ground, 5736.9), 0.199);
    let mut block = |p, size, color| site.block(m, p, size, color);
    for (a, end, front, back) in [
        (0., 99.7, 0., -51.9),
        (99.7, 109., 0., -42.7),
        (109., 281.1, 16.2, -42.7),
    ] {
        let (u, v) = ((a + end) * 0.5, (front + back) * 0.5);
        let (w, d) = (end - a, front - back);
        block([u, 1., v], [w, 32., d], SLATE);
        block([u, -3., v], [w + 0.1, 19., d + 0.55], CAST | 0x9c9c96);
        for h in [7., 12., 17.] {
            block([u, h, v], [w + 0.35, 1.54, d + 1.9], WHITE);
        }
        for side in [-1., 1.] {
            let z = v + side * d * 0.5;
            let mut j = a + 2.;
            while j < end {
                block([j, 11.8, z], [0.74, 10., 1.18], WHITE);
                j += 10.;
            }
            block([u, 9.8, z], [w, 1.5, 0.22], 0x82a49f);
            block([u, 15.8, z], [w, 0.18, 0.26], LIT | 0xffe0a6);
            let mut j = a + 5.;
            while j < end - 3. {
                block([j, 3.6, z + side * 0.36], [6., 4.8, 0.31], 0x465758);
                block([j, 6.12, z + side * 1.37], [6.5, 0.27, 3.18], 0x83a4a8);
                j += 8.;
            }
        }
    }
    block([141., 24., -34.], [111., 12., 17.], 0x52818e);
    block([141., 30.3, -34.], [112., 0.7, 18.], WHITE);
    block([140., 17.96, -6.], [91., 0.35, 20.], 0x72856b);
    for u in [108., 124., 140., 156., 172.] {
        block([u, 18.45, 2.], [12., 0.66, 2.], WHITE);
        block([u, 19.12, 2.], [11.5, 0.78, 1.6], 0x46654e);
    }
    for i in 0..9 {
        let u = 37. + 15. * i as f32;
        let (v, top) = if u < 112. {
            (3., 6.8 + (u - 28.).min(60.) * 5.5 / 60.)
        } else {
            (19., 12.3 + (u - 114.) * 5.1 / 45.)
        };
        block([u, top / 2. - 2., v], [1.11, top + 4., 1.23], 0xb6b8b5);
    }
    for i in 0..21 {
        let u = 113. + 8. * i as f32;
        block([u, 8.7, 17.], [7.81, 2.86, 0.24], 0x81a6ae);
        for dx in [-3.8, 0.] {
            block([u + dx, 8.7, 17.16], [0.12, 2.94, 0.15], WHITE);
        }
        block([u, 13.6, 17.23], [7.3, 0.59, 0.33], 0x738089);
        if i % 3 != 0 {
            block([u, 5.35, 16.99], [4.81, 0.19, 0.11], LIT | 0xffdba6);
        }
    }
    site.rim(m, [28., 6.8], [88., 12.3], 2.4, 4.8);
    site.rim(m, [88., 12.3], [114., 12.3], 2.4, 4.8);
    site.rim(m, [114., 12.3], [159., 17.4], 18.7, 4.8);
    for side in [-1., 1.] {
        wing(m, &site, side);
    }
}

fn wing(m: &mut Mesh, site: &Site, side: f32) {
    let (origin, front, depth, bays, top) = if side > 0. {
        (281.1, 16.2, 58.9, 25, 34.)
    } else {
        (0., 0., 51.9, 29, 31.)
    };
    let v = front - depth / 2.;
    let u = |d: f32| origin - side * d;
    let span = (bays - 5) as f32 * 3.35 + 5.;
    let mut block = |p, size, color| site.block(m, p, size, color);
    for j in 0..bays {
        let x = 6. + j as f32 * 3.35;
        let h = f32::min(top, 17. + (span + 17. - x) * (top - 17.) / 17.);
        let mid = (17. + h) / 2.;
        block([u(x), mid, v], [3.37, h - 17., depth], 0x426879);
        for f in [-1., 1.] {
            let z = v + f * depth / 2.;
            block([u(x), mid, z], [1.52, h - 17., 0.4], 0xb9d9d5);
            for k in 0..3 {
                let y = 19. + k as f32 * (top - 17.) / 3.;
                if y + 0.7 < h {
                    // WINDOW lets the native shader light rooms as time changes.
                    block(
                        [u(x + 1.65), y, z + f * 0.13],
                        [1.71, 1.29, 0.26],
                        WINDOW | 0x273e4d,
                    );
                }
            }
        }
    }
    for k in 0..6 {
        let h = 18. + k as f32 * (top - 18.) / 6.;
        let w = span + 12.6 - 17. * (h - 17.) / (top - 17.);
        block([u(4.4 + w / 2.), h, front + 0.26], [w, 0.1, 0.16], SLATE);
    }
    block([u(-0.21), 6.02, v], [0.48, 1.58, depth - 1.], WHITE);
    for i in -3..=3 {
        let z = v + i as f32 * 6.35;
        block([u(-0.19), 2.51, z], [0.54, 5.66, 5.64], 0x475763);
        block([u(-0.69), 5.29, z], [1.54, 0.2, 6.01], 0x7899a2);
        block([u(-0.18), 13.8, z], [0.56, 2.55, 5.9], 0x526b77);
        block([u(-0.46), 9.45, z], [0.34, 1.72, 5.9], 0x60737e);
        for dx in [-1.48, 1.48] {
            block([u(-0.53), 13.8, z + dx], [0.14, 2.67, 0.12], WHITE);
        }
        if i % 2 != 0 {
            block([u(-0.52), 14.34, z], [0.14, 0.34, 5.77], LIT | 0xc5dbde);
        }
    }
    let outline = [
        [9., 17.4],
        [5.6, 18.1],
        [1.1, top - 2.35],
        [1.15, top - 1.3],
        [2., top - 0.35],
        [3.5, top],
        [span - 3., top],
        [span, top - 0.45],
        [span + 2., top - 1.32],
        [span + 16., 17.9],
        [span + 19., 17.4],
    ];
    for pair in outline.windows(2) {
        let [[x0, h0], [x1, h1]] = [pair[0], pair[1]];
        site.rim(m, [u(x0), h0], [u(x1), h1], v, depth + 2.);
    }
    // The blue sign follows the rake of the projecting end, not the track.
    // https://minio.nculture.org/amsweb-opt/multimedia_assets/118/28918/8834/c/28918-full-size.jpg
    let slope = 4.5 / (top - 20.45);
    let center = site.at([u(1.1 + 3.3 * slope - 0.82), top - 5.65, v]);
    let right = -side * site.v;
    let up = (Vec3::Y + side * site.u * slope).normalize();
    let x = right * (depth + 1.9) * 0.5;
    let y = up * 3.13;
    m.tinted_quad(
        [
            center - x - y,
            center + x - y,
            center + x + y,
            center - x + y,
        ],
        [
            LIT | 0x0c255d,
            LIT | 0x0c255d,
            LIT | 0x275896,
            LIT | 0x275896,
        ],
    );
    let ink = center + right.cross(up) * 0.05;
    for (text, h, offset) in [
        ("노량진수산시장", 3.65, 0.52),
        (
            "N O R Y A N G J I N   F I S H E R I E S   W H O L E S A L E   M A R K E T",
            0.78,
            -2.1,
        ),
    ] {
        lettering(
            m,
            Weight::Bold.face(),
            text,
            ink + up * offset,
            right,
            up,
            depth * 0.65,
            h,
            LIT | 0xffffff,
            40.,
        );
    }
    for sign in [-1., 1.] {
        let crest = ink + right * sign * depth * 0.41;
        for i in 0..12 {
            let point = |j: i32| {
                let t = j as f32 / 12.;
                crest
                    + right * ((t - 0.5) * 7.)
                    + up * (2. * t - 1. + 0.65 * (std::f32::consts::TAU * t).sin())
            };
            m.beam(point(i), point(i + 1), 0.12, 0.36, LIT | 0x87d5ed);
        }
    }
}

pub(super) fn build(m: &mut Mesh, route: &Route, land: &Land) {
    if land.nearest(-3558., 5695.).1 <= 2400. {
        market(m, land.ground(-3558., 5695.));
    }
    if !route.code.starts_with("K1") || land.nearest(-3233., 5751.).1 > 950. {
        return;
    }
    if let Some(stop) = route.stops.iter().find(|s| s.code == "136") {
        grounds(m, route.sample(stop.d).p.y);
    }
}

// Positive u is west (Daebang), v north (river). The wall ends at the
// open fence; leave the footbridge landing on the field side.
// https://sjhitec.co.kr/galleryboard/?bmode=view&idx=6644056
fn grounds(m: &mut Mesh, rail: f32) {
    let site = Site::new(Vec3::new(-3233., rail, 5751.), 0.13045 / 0.99145);
    let site = Site {
        u: -site.u,
        v: -site.v,
        ..site
    };
    let mut block = |p, size, color| site.block(m, p, size, color);
    for n in (-258..162).step_by(6) {
        let u = n as f32 + 3.;
        let top = if n < -112 { 1.72 } else { 1.46 };
        block(
            [u, top - 6., 57.],
            [6., 12., 0.37],
            CAST | if n % 18 == 0 { 0xaea89a } else { 0xb7afa1 },
        );
        block([u, top, 57.], [6., 0.16, 0.54], 0xaca69b);
        block(
            [u - 3., top - 2.35, 56.82],
            [0.24, 4.92, 0.34],
            CAST | 0x969287,
        );
        block([u, top - 0.48, 56.79], [6., 0.046, 0.078], 0x908a80);
        if (-234..-132).contains(&n) {
            block([u, -6.52, 40.5], [6., 12., 33.], 0x928570);
        }
    }
    let v = |u: f32| 57. - 10. * ((u - 162.) / 36.).min(1.);
    for n in (162..450).step_by(6) {
        let u = n as f32;
        site.block(m, [u, 0.61, v(u)], [0.12, 1.86, 0.12], 0x848987);
        for h in [0.18, 0.83, 1.48, -6.] {
            let a = site.at([u, h, v(u)]);
            let b = site.at([u + 6., h, v(u + 6.)]);
            if h < 0. {
                m.beam(a, b, 0.34, 12., CAST | 0xada99b);
            } else {
                m.beam(a, b, 0.036, 0.068, 0x78817c);
            }
        }
    }
    baseball(m, &site);
    football(m);
}

// OSM 688383917. The high net continues round the east end of the diamond.
fn baseball(m: &mut Mesh, site: &Site) {
    site.block(m, [-171., -7.99, 101.], [96., 12., 72.], 0x477446);
    site.block(m, [-146., -1.97, 88.], [33., 0.075, 33.], 0xa55448);
    site.block(m, [-146., -1.91, 88.], [26., 0.055, 26.], 0x4c7e4a);
    let posts = [
        (-221., 65.),
        (-201., 66.),
        (-181., 68.),
        (-161., 69.),
        (-141., 70.),
        (-122., 74.),
        (-117., 89.),
        (-120., 109.),
        (-130., 131.),
        (-142., 157.),
        (-165., 159.),
        (-187., 161.),
        (-208., 141.),
        (-224., 114.),
        (-223., 89.),
    ];
    let height = |j: usize| if j < 8 { 18. } else { 14. };
    for (j, &(u, v)) in posts.iter().enumerate() {
        let next = (j + 1) % posts.len();
        let (w, r) = posts[next];
        let h = height(j);
        site.block(m, [u, h / 2. - 2., v], [0.26, h + 4., 0.26], 0x34383a);
        for t in [1., 0.77, 0.49, 0.2] {
            m.beam(
                site.at([u, t * h, v]),
                site.at([w, t * height(next), r]),
                0.025,
                0.05,
                0x3a4144,
            );
        }
        if matches!(j, 1 | 4 | 8 | 12) {
            site.block(m, [u, h, v], [3., 1.46, 0.31], 0x686b6a);
            for dx in [-1., 0., 1.] {
                site.block(m, [u + dx, h, v + 0.19], [0.74, 1.09, 0.09], LIT | 0xb8c9cf);
            }
        }
    }
}

// OSM 606419989: the 105 x 67 m pitch has its own bearing and datum.
fn football(m: &mut Mesh) {
    let site = Site::new(Vec3::new(-3246., 22.5, 5629.), 20.4 / 102.7);
    let mut block = |p, size, color| site.block(m, p, size, color);
    block([0., -5., 0.], [112., 10., 74.], 0xa85c53);
    for i in 0..14 {
        block(
            [7.5 * (i as f32 - 6.5), 0.035, 0.],
            [7.5, 0.07, 67.],
            if i % 2 == 0 { 0x437243 } else { 0x508549 },
        );
    }
    for side in [-1., 1.] {
        block([0., 0.09, 33. * side], [104., 0.04, 0.15], 0xe2e2d7);
        block([52. * side, 0.09, 0.], [0.15, 0.04, 66.], 0xe2e2d7);
    }
    block([0., 0.09, 0.], [0.15, 0.04, 66.], 0xe2e2d7);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::{Atlas, index, read};

    #[test]
    fn six_tracks_share_one_site_and_distant_windows_skip_it() {
        let atlas = Atlas {
            terrain: index(read("seoul-dem.bin")),
            ..Atlas::default()
        };
        let mut reference = None;
        let mut count = 0;
        for route in Route::catalog().iter().filter(|r| r.code.starts_with("K1")) {
            let Some(stop) = route.stops.iter().find(|s| s.code == "136") else {
                continue;
            };
            let mut land = Land {
                atlas: &atlas,
                samples: (-24..=24)
                    .map(|i| route.sample(stop.d + i as f32 * 20.))
                    .collect(),
                campus: None,
                konkuk: None,
            };
            let mut mesh = Mesh::default();
            build(&mut mesh, route, &land);
            let bytes = bytemuck::cast_slice::<_, u8>(&mesh.vertices);
            if let Some(first) = &reference {
                assert!(bytes == first, "{} {}", route.code, route.dir);
            } else {
                reference = Some(bytes.to_vec());
                let positions = mesh.vertices.iter().map(|vertex| {
                    Vec3::from_slice(bytemuck::cast_slice(std::slice::from_ref(vertex)))
                });
                let mut bounds = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
                for p in positions {
                    assert!(p.is_finite());
                    bounds = (bounds.0.min(p), bounds.1.max(p));
                }
                // West roof, east wall and top of the taller glazed wing.
                assert!((-3710. ..-3700.).contains(&bounds.0.x));
                assert!((-2990. ..-2975.).contains(&bounds.1.x));
                assert!((57. ..60.).contains(&bounds.1.y));
            }
            land.samples = vec![route.sample(stop.d - 5000.)];
            let mut far = Mesh::default();
            build(&mut far, route, &land);
            assert!(far.vertices.is_empty());
            count += 1;
        }
        assert_eq!(count, 6);
    }
}
