//! `src/scene/stations/town.ts`. Buildings with a model of their own, by the
//! centre in the common data.
use super::super::geometry::Batch;
use super::super::materials::LightMode;
use super::super::seoul_facades::SeoulBlock;
use super::airport_mall::airport_block;
use super::arex_town::arex_block;
use super::hongdae_mall::hongdae_block;
use super::line2_town::{line2_block, line2_size};
use super::line34_giants::giant_size;
use super::line34_greenhouses::is_greenhouse;
use super::line34_town::line34_block;
use super::line56_town::line56_block;
use super::line78_town::line78_block;
use super::maglev_town::maglev_block;
use super::town_parts::{Block, Pen, turn};
use crate::js;

fn lookup(row: &SeoulBlock) -> Option<Block> {
    // Only the app has those of Lines 5 and 6.
    if !crate::material::WEB_LOOK
        && let Some(block) = line56_block(row.x, row.z).or_else(|| hongdae_block(row.x, row.z)).or_else(|| airport_block(row.x, row.z))
    {
        return Some(block);
    }
    if row.x < -27000. {
        maglev_block(row.x, row.z).or_else(|| arex_block(row.x, row.z))
    } else {
        line34_block(row.x, row.z).or_else(|| line2_block(row.x, row.z)).or_else(|| line78_block(row.x, row.z))
    }
}
/// Corrects the height that the far view and the roof queries use.
pub fn named_row(row: &mut SeoulBlock) {
    if let Some(block) = lookup(row) {
        row.h = block.height;
        if let Some([w, l]) = line2_size(row.x, row.z).or_else(|| giant_size(row.x, row.z)) {
            (row.w, row.l) = (w, l);
        }
    }
}
/// Draws a named building and reports whether the common one is replaced.
pub fn named_building(b: &Batch, row: &SeoulBlock, ground: f64, mode: LightMode) -> bool {
    let Some(block) = lookup(row) else { return false };
    let d = Pen { b, y: ground, mode };
    let plan = turn(match (block.plan, &row.outline) {
        (Some(plan), _) => plan.to_vec(),
        (None, Some(ring)) => ring.as_chunks::<2>().0.iter().map(|[x, z]| [row.x + x, row.z + z]).collect(),
        // A form and a greenhouse need walls: the plain rectangle of the record.
        (None, None) if block.form.is_some() || is_greenhouse(row.x, row.z) => {
            let (c, s) = (js::cos(row.yaw * 0.001), js::sin(row.yaw * 0.001));
            [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]
                .map(|[u, v]| (u * row.w, v * row.l))
                .map(|(u, v)| [row.x + c * u - s * v, row.z + s * u + c * v])
                .to_vec()
        }
        (None, None) => vec![],
    });
    if let Some(form) = block.form.filter(|_| !plan.is_empty()) {
        form.draw(&d, &plan);
    }
    if let Some(draw) = block.draw {
        draw(&d, &plan);
    }
    true
}
