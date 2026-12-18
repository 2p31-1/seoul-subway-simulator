//! src/scene/noryangjin-market.ts
use crate::geom::{v3, Vector3};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;

// Keep the mapped footprint fixed in the world across all six running tracks.
// u increases west towards Daebang, v north towards the river.
struct Site<'a> {
    b: &'a Batch,
    x: f64,
    y: f64,
    z: f64,
    yaw: f64,
    c: f64,
    s: f64,
}
fn site(b: &Batch, x: f64, y: f64, z: f64, yaw: f64) -> Site<'_> {
    Site { b, x, y, z, yaw, c: js::cos(yaw), s: js::sin(yaw) }
}
impl Site<'_> {
    fn at(&self, u: f64, h: f64, v: f64) -> Vector3 {
        let Site { x, y, z, c, s, .. } = *self;
        v3(x - c * u - s * v, y + h, z + s * u - c * v)
    }
    fn box_(&self, key: Mat, u: f64, h: f64, v: f64, w: f64, height: f64, depth: f64, color: u32) {
        let Site { b, x, y, z, yaw, c, s } = *self;
        b.block(key, x - c * u - s * v, y + h, z + s * u - c * v, w, height, depth, color, yaw);
    }
}

// The building itself is streamed by cityscape.ts. Only the adjacent
// railway boundary, stores apron and playing fields belong to track batches.
pub fn noryangjin_market(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    let Some(h) = &c.track.han else { return };
    if z < h.noryangjin - 460. || a > h.noryangjin + 460. {
        return;
    }
    let owns = |n: f64| a <= h.noryangjin + n * c.dir && h.noryangjin + n * c.dir < z;
    let rail = c.frame(h.noryangjin).y;
    let yaw = js::atan2(0.13045, 0.99145);
    let field = site(b, -3233., rail, 5751., yaw);
    let at = |u: f64, h: f64, v: f64| field.at(u, h, v);
    let box_ = |key: Mat, u: f64, h: f64, v: f64, w: f64, height: f64, depth: f64, color: u32| {
        field.box_(key, u, h, v, w, height, depth, color)
    };
    // The old market occupied the sports grounds. Leave the stairs of the
    // station footbridge outside the railway fence, on the field side.
    // Wall limits and heights estimated from the baseball ground photograph.
    // https://sjhitec.co.kr/galleryboard/?bmode=view&idx=6644056
    for n in js::upto(-258., 162., 6.) {
        if !owns(n + 3.) {
            continue;
        }
        let top = if n < -112. { 1.72 } else { 1.46 };
        box_(Mat::CEMENT, n + 3., top - 6., 57., 6., 12., 0.37, if n % 18. != 0. { 0xb7afa1 } else { 0xaea89a });
        box_(Mat::BASE, n + 3., top, 57., 6., 0.16, 0.54, 0xaca69b);
        box_(Mat::CEMENT, n, top - 2.35, 56.82, 0.24, 4.92, 0.34, 0x969287);
        box_(Mat::BASE, n + 3., top - 0.48, 56.79, 6., 0.046, 0.078, 0x908a80);
        // Support the rail and sleeper stacks on the level yard shoulder.
        if n >= -234. && n < -132. {
            box_(Mat::BASE, n + 3., -6.52, 40.5, 6., 12., 33., 0x928570);
        }
    }
    // At the new market the solid wall gives way to an open fence.
    let v = |u: f64| 57. - 10. * js::min(1., (u - 162.) / 36.);
    for n in js::upto(162., 450., 6.) {
        if !owns(n + 3.) {
            continue;
        }
        box_(Mat::STEEL, n, 0.61, v(n), 0.12, 1.86, 0.12, 0x848987);
        for height in [0.18, 0.83, 1.48] {
            b.rod(Mat::BASE, at(n, height, v(n)), at(n + 6., height, v(n + 6.)), 0.036, 0x78817c, 0.068);
        }
        let delta = v(n + 6.) - v(n);
        let p = at(n + 3., -6., v(n + 3.));
        b.block(Mat::CEMENT, p.x, p.y, p.z, js::hypot(&[6., delta]), 12., 0.34, 0xada99b, yaw - js::atan2(delta, 6.));
    }
    // OSM 688383917: tall black ball-stop poles along the diamond.
    if owns(-172.) {
        box_(Mat::BASE, -171., -7.99, 101., 96., 12., 72., 0x477446);
        box_(Mat::BASE, -146., -1.97, 88., 33., 0.075, 33., 0xa55448);
        box_(Mat::BASE, -146., -1.91, 88., 26., 0.055, 26., 0x4c7e4a);
        let posts = [
            [-221., 65.],
            [-201., 66.],
            [-181., 68.],
            [-161., 69.],
            [-141., 70.],
            [-122., 74.],
            [-117., 89.],
            [-120., 109.],
            [-130., 131.],
            [-142., 157.],
            [-165., 159.],
            [-187., 161.],
            [-208., 141.],
            [-224., 114.],
            [-223., 89.],
        ];
        for j in js::range(0., posts.len() as f64) {
            let [u, v] = posts[j as usize];
            let [w, r] = posts[((j + 1.) % posts.len() as f64) as usize];
            let high = if j < 8. { 18. } else { 14. };
            let next = if j + 1. < 8. || j == posts.len() as f64 - 1. { 18. } else { 14. };
            box_(Mat::BASE, u, high / 2. - 2., v, 0.26, high + 4., 0.26, 0x34383a);
            for t in [1., 0.77, 0.49, 0.2] {
                b.rod(Mat::BASE, at(u, t * high, v), at(w, t * next, r), 0.025, 0x3a4144, 0.05);
            }
            if j == 1. || j == 4. || j == 8. || j == 12. {
                box_(Mat::STEEL, u, high, v, 3., 1.46, 0.31, 0x686b6a);
                for dx in [-1., 0., 1.] {
                    box_(Mat::LIGHT, u + dx, high, v + 0.19, 0.74, 1.09, 0.09, 0xb8c9cf);
                }
            }
        }
    }
    // OSM 606419989: the adjacent 105 x 67 m football pitch.
    if owns(0.) {
        let turf = site(b, -3246., 22.5, 5629., js::atan2(20.4, 102.7));
        let turf = |key: Mat, u: f64, h: f64, v: f64, w: f64, height: f64, depth: f64, color: u32| {
            turf.box_(key, u, h, v, w, height, depth, color)
        };
        turf(Mat::BASE, 0., -5., 0., 112., 10., 74., 0xa85c53);
        for i in (0..14).map(f64::from) {
            turf(Mat::BASE, 7.5 * (i - 6.5), 0.035, 0., 7.5, 0.07, 67., if i % 2. != 0. { 0x437243 } else { 0x508549 });
        }
        for side in [-1., 1.] {
            turf(Mat::BASE, 0., 0.09, 33. * side, 104., 0.04, 0.15, 0xe2e2d7);
            turf(Mat::BASE, 52. * side, 0.09, 0., 0.15, 0.04, 66., 0xe2e2d7);
        }
        turf(Mat::BASE, 0., 0.09, 0., 0.15, 0.04, 66., 0xe2e2d7);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::Value;
    use crate::scene::guro_yard::fixture::{course, drawn};

    #[test]
    fn same_as_web() {
        crate::oracle::check("scene/noryangjin-market", |_, input| {
            let c = course(input);
            let spans = input["spans"].list();
            Value::List(spans.iter().map(|s| drawn(&c, |b| noryangjin_market(b, s[0].num(), s[1].num()))).collect())
        });
    }
}
