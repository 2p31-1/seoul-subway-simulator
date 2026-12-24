//! What `portrait` works out about the light on heads and hands, baked into
//! `faces/marks.bin`: it takes seconds, and the first passengers are wanted
//! at once. `scripts/passengers/marks.sh` writes the file anew.
use super::faces;
use super::wardrobe::HANDS;

const BAKED: &[u8] = include_bytes!("faces/marks.bin");
const PARTS: usize = faces::HEADS + HANDS;

/// Four letters, where each part ends, and the parts: the heads, then the
/// hands. A byte is a share from 0 to 1.
fn part(i: usize) -> &'static [u8] {
    let (name, rest) = BAKED.split_at(4);
    assert_eq!(name, b"SRL1");
    let (ends, all) = rest.split_at(PARTS * 4);
    let end = |i: usize| u32::from_le_bytes(ends[i * 4..][..4].try_into().unwrap()) as usize;
    &all[if i == 0 { 0 } else { end(i - 1) }..end(i)]
}
/// Of a head, sheet after sheet: see `Head::light`.
pub fn head(i: usize) -> &'static [u8] {
    part(i)
}
/// How open each vertex of a pair of hands is.
pub fn hands(i: usize) -> &'static [u8] {
    part(faces::HEADS + i)
}
pub fn byte(share: f64) -> u8 {
    (share.clamp(0., 1.) * 255.).round() as u8
}

/// Works all of it out again.
#[cfg(test)]
fn bake() -> Vec<Vec<u8>> {
    use super::{hand, portrait};
    use rayon::prelude::*;
    let heads = (0..faces::HEADS).into_par_iter().map(|i| {
        let mut head = faces::head(i);
        head.tuck();
        head.light()
    });
    let hands = (0..HANDS).into_par_iter().map(|i| portrait::light_on(&hand::hands(i % hand::SHAPES, hand::FINGERS[i / hand::SHAPES])));
    heads.chain(hands).collect()
}

/// `RIDER_LIGHT=<file>` stores what it finds instead.
#[test]
fn the_baked_light_is_that_of_the_meshes() {
    let parts = bake();
    if let Ok(file) = std::env::var("RIDER_LIGHT") {
        let mut out = b"SRL1".to_vec();
        let mut end = 0u32;
        for p in &parts {
            end += p.len() as u32;
            out.extend(end.to_le_bytes());
        }
        out.extend(parts.concat());
        return std::fs::write(file, out).unwrap();
    }
    for (i, fresh) in parts.iter().enumerate() {
        let baked = part(i);
        assert_eq!(baked.len(), fresh.len(), "part {i}: run scripts/passengers/marks.sh");
        let most = baked.iter().zip(fresh).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
        assert!(most <= 1, "part {i} is {most} off: run scripts/passengers/marks.sh");
    }
}
