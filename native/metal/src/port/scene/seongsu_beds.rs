//! What grows in the stone planters before the arcade at Seongsu: a clipped hedge and two
//! pines, all of it evergreen (1492, 1493, 1494, people in winter coats). Sizes are read
//! against the people and the shops there, est. The beds lie on the ground, so all trains
//! pass the same ones.
use super::flora;
use super::geometry::{Batch, random};
use super::pine::pine;
use super::props::form::{Form, MATTE, Made};
use crate::geom::{Vector3, v3};
use crate::js;
use std::sync::LazyLock;

/// The shade inside the hedge.
const GREEN: u32 = 0x2c3a28;
/// Length, height and depth of a third of the hedge, and of the one in the low box before it.
const HEDGES: [[f64; 3]; 2] = [[1.84, 0.5, 1.24], [1.68, 0.34, 0.68]];
/// The thirds are cut one after the other, never quite level.
const LOWER: f64 = 0.16;

fn hedges() -> &'static [Made; 2] {
    static MADE: LazyLock<[Made; 2]> = LazyLock::new(|| {
        HEDGES.map(|[w, h, l]| {
            let mut f = Form::default();
            // 잎의 겉보다 안쪽에 둬서 잎 사이로 그늘진 속만 보인다.
            f.block(MATTE, GREEN, [0., h * 0.42, 0.], [w * 0.94, h * 0.84, l * 0.78], 0.09);
            f.done()
        })
    });
    &MADE
}

/// The bed whose middle is at `u`, `v` with its soil at `y`. `point` goes from the axis of
/// the street to the world, `yaw` is the way the street runs.
pub(super) fn grow(b: &Batch, point: &dyn Fn(f64, f64, f64) -> Vector3, [u, y, v]: [f64; 3], yaw: f64) {
    let rng = random(21104. + (u + 64.) * 31.);
    let hedge = |made: &Made, p: Vector3, [w, h, l]: [f64; 3]| {
        let grey = 226 + js::floor(rng.next() * 30.) as u32;
        let tall = 1. - LOWER * rng.next();
        made.scaled(b, p, yaw, v3(1., tall, 1.), grey << 16 | grey << 8 | grey);
        // 덩어리는 어두운 속으로 남고 잎이 그 겉을 덮는다.
        flora::hedge(b, flora::Shrub::Boxwood, p, yaw, [w, h * tall + 0.03, l], false);
    };
    for k in [-1., 0., 1.] {
        hedge(&hedges()[0], point(u + k * 1.78, y - 0.02, v), HEDGES[0]);
    }
    hedge(&hedges()[1], point(u + 1.76, y - 0.28, v - 1.56), HEDGES[1]);
    for k in [-1., 1.] {
        let p = point(u + k * 1.5 + (rng.next() - 0.5) * 0.7, y, v + (rng.next() - 0.5) * 0.4);
        pine(b, p.x, p.y, p.z, 3.4 + rng.next() * 1.3, &rng);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::WEB_LOOK;
    use crate::model::Shape;
    use crate::scene::props::trees_kr::Species;
    use crate::scene::seoul_facades::{FOLIAGE, load_seoul_trees};
    use crate::scene::storefronts::testing::batch;
    use std::sync::Arc;

    /// Pines keep their leaves in January, and no two beds are cut or grown alike.
    #[test]
    fn the_beds_are_evergreen_and_differ() {
        // The nearest form of a pine: one draw of needles for each tree, where the web has three crowns.
        let needles: Vec<_> = flora::trees(Species::Pine).iter().flat_map(|t| [false, true].map(|young| t.shapes(young)[0].leaves.clone())).collect();
        let stays = |c: [f32; 3]| c[2] > 0.74_f32 * c[0];
        assert!(needles.iter().all(|g| g.whole().vertices.iter().all(|v| stays(v.color))));
        let many: usize = if WEB_LOOK { 6 } else { 2 };
        let mut seen: Vec<Vec<f32>> = vec![];
        for u in [-31.0_f64, -15.0_f64, 1.0_f64, 17.0_f64, 33.0_f64] {
            let b = batch();
            load_seoul_trees(&b.kit);
            // Off the line, where no street is known.
            grow(&b, &|u, y, v| v3(u, y, v + 400.0_f64), [u, 1.0_f64, 0.0_f64], 0.0_f64);
            let model = b.finish();
            let (mut tall, mut crowns): (Vec<f32>, usize) = (vec![], 0);
            for draw in &model.draws {
                let Shape::Standard(shape) = &draw.shape else { continue };
                if hedges().iter().any(|made| made.has(shape)) {
                    tall.extend(draw.instances.iter().map(|i| i.columns[1][1]));
                }
                let near = draw.range.as_ref().is_none_or(|r| r.near == 0.0_f64);
                if draw.material == FOLIAGE || near && needles.iter().any(|g| Arc::ptr_eq(g, shape)) {
                    crowns += draw.instances.len();
                    // The shader keeps the leaves on with 0.9 times as much blue as red.
                    assert!(draw.instances.iter().all(|i| i.color[2] > 0.9_f32 * i.color[0]), "{u}");
                }
            }
            assert_eq!((tall.len(), crowns), (4_usize, many), "{u}");
            assert!(tall.iter().all(|h| (1.0_f32 - LOWER as f32 - 0.001_f32..=1.001_f32).contains(h)), "{u}: {tall:?}");
            assert!(!seen.contains(&tall), "{u}: {tall:?}");
            seen.push(tall);
        }
    }
}
