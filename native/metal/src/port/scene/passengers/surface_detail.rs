//! Finishes for the copies in the passenger racks. Keep the source geometry
//! used by the pose, fitting, light and mesh reduction calculations intact.
//! All nine lists of triangles index the same colours, including at a change
//! of distance. No extra material, layer, vertex stream or draw is needed.
use super::cast::Lamps;
use super::faces::HEADS;
use super::portrait::{LAYERS, Layer};
use super::rig::{self, V3, Zone};
use super::wardrobe::{self, PIECES, Piece};
use crate::course::{Course, Platform, STEP};
use crate::geom::{ExtraData, Geometry, Vertex};
use crate::lines::smoothstep;

mod bags;
mod hair;
mod outerwear;
mod shoes;

/// Original attributes of a point on the resting person, before a dye is
/// picked or the bones are posed. The index is local to the uncut mesh.
#[derive(Clone, Copy, Default)]
struct Point {
    index: usize,
    pos: [f32; 3],
    n: [f32; 3],
    rgb: [f32; 3],
    bones: [usize; 3],
    weights: [f32; 3],
    zone: usize,
    uv: [f32; 2],
    mark: Option<[f32; 4]>,
}

fn attribute<'a, const N: usize>(g: &'a Geometry, name: &str) -> Option<&'a [[f32; N]]> {
    let channel = g.extra.iter().find(|e| e.name == name)?;
    let ExtraData::F32(data) = &channel.data else { return None };
    (channel.size == N && data.len() == N * g.vertices.len()).then(|| data.as_chunks::<N>().0)
}

/// Call in thin::Rack::new just after copying the vertices of one whole:
/// super::surface_detail::apply(first + k * step, whole, &mut mesh.vertices[base as usize..]);
/// Count absent portrait layers in k. Neither the slot in the draw list nor
/// the zone alone identifies a hairstyle: eyebrows and lashes share its dye.
pub(super) fn apply(slot: usize, whole: &Geometry, out: &mut [Vertex]) {
    if out.len() != whole.vertices.len() || !whole.has.color || !whole.has.normal {
        return;
    }
    let (piece, marks) = if let Some(nth) = slot.checked_sub(PIECES) {
        let head = nth / LAYERS.len();
        if head >= HEADS || LAYERS[nth % LAYERS.len()] != Layer::Hair || !whole.has.uv {
            return;
        }
        let Some(marks) = attribute::<4>(whole, "riderMark") else { return };
        (Piece::Hair(head), Some(marks))
    } else {
        let Some(piece) = Piece::all().nth(slot) else { return };
        match piece {
            Piece::Hair(_) | Piece::Bottom(_) => {}
            Piece::Bag(i) if i < wardrobe::BARE => {}
            Piece::Top(0 | 1 | 3 | 4 | 8 | 9) => {}
            _ => return,
        }
        (piece, None)
    };
    let (Some(bones), Some(weights)) = (attribute::<4>(whole, "riderBones"), attribute::<3>(whole, "riderWeights")) else {
        return;
    };
    for (index, (v, copy)) in whole.vertices.iter().zip(out).enumerate() {
        let [a, b, c, zone] = bones[index];
        let p = Point {
            index,
            pos: v.position,
            n: v.normal,
            rgb: v.color,
            bones: [a, b, c].map(|k| k as usize),
            weights: weights[index],
            zone: zone as usize,
            uv: v.uv,
            mark: marks.map(|m| m[index]),
        };
        if p.mark.is_some() && !p.uv.into_iter().all(f32::is_finite) {
            continue;
        }
        let gain = match piece {
            Piece::Hair(i) if p.zone == Zone::Hair as usize => hair::tone(i, p),
            Piece::Bottom(i) if p.zone == Zone::Shoes as usize || p.zone == Zone::Fixed as usize => shoes::tone(i, p),
            Piece::Bag(i) if p.zone == Zone::Bag as usize => bags::tone(i, p),
            Piece::Top(i) if p.zone == Zone::Outer as usize => outerwear::tone(i, p),
            _ => continue,
        };
        // This is a linear multiplier of the person's colour. In particular
        // white in an atlas mesh is neutral, not a highlight to clip at 1.
        for (j, scale) in gain.into_iter().enumerate() {
            if scale.is_finite() {
                copy.color[j] = v.color[j] * scale.clamp(0.65, 1.30);
            }
        }
    }
}

/// Light reflected onto people along a lit underground platform, outside
/// the range of the moving bank of lights in world::lighting. Only for the
/// passengers of this stop. Use the default in halls, on streets and for
/// passengers of other platforms. No light is inferred from a missing Glow.
#[derive(Clone, Copy, Default)]
pub(super) struct PlatformFill {
    centre: V3,
    along: [f64; 2],
    grade: f64,
    half: f64,
}

impl PlatformFill {
    /// At the start of a boarding update. 'lit' is an explicit permission
    /// from the scene, not the power of a nearby train or the time of day.
    pub(super) fn new(c: &Course, st: &Platform, lit: bool) -> Self {
        if !lit || !c.line.code.starts_with('K') || st.absent || st.outside || st.stop.code == "P144-1" || !st.half.is_finite() || st.half <= 0. {
            return Self::default();
        }
        // Suppress the fill even on a partly open platform at a portal.
        let a = st.d - st.half;
        let z = st.d + st.half;
        let first = (a / STEP).ceil() as isize;
        let last = (z / STEP).floor() as isize;
        if !c.tunnel(a) || !c.tunnel(z) || !(first..=last).all(|i| c.tunnel(i as f64 * STEP)) {
            return Self::default();
        }
        let p = c.place(st.d, 0., c.line.train.floor - 0.026);
        Self {
            centre: [p.x, p.y, p.z],
            along: [p.dx, p.dz],
            grade: c.grade(st.d),
            half: st.half,
        }
    }

    /// World coordinates of feet and eye, before subtracting the cast base.
    /// Leave existing outdoor light, powered cabin light and the street
    /// sentinel alone. A zero share keeps both real lamps and cloth shading.
    pub(super) fn light(&self, mut lamps: Lamps, at: V3, eye: V3) -> Lamps {
        if self.half <= 0. || lamps.power < 0. || !(0.0..1.).contains(&lamps.inside) || lamps.glow != Default::default() {
            return lamps;
        }
        let [dx, dz] = self.along;
        let [x, y, z] = rig::sub(at, self.centre);
        let d = x * dx + z * dz;
        let across = (x * dz - z * dx).abs();
        let height = (y - d * self.grade).abs();
        let distance = ((at[0] - eye[0]) * dx + (at[2] - eye[2]) * dz).abs();
        // The frame is the tangent at mid-platform. Fade near its limits
        // and on stairs rather than leaking light through the floor above.
        let reach = smoothstep(0., 3., self.half - d.abs()) * (1. - smoothstep(10., 14., across)) * (1. - smoothstep(0.30, 0.85, height));
        // The four scene lights fade at 9..15 m. This estimate is at most
        // one fifth of the usual platform light in glow.rs. The shader adds
        // half its length to indirect light, even in a doorway.
        let strength = 0.36 * reach * smoothstep(9., 15., distance) * (1. - lamps.inside);
        if strength.is_finite() && strength > 0. {
            lamps.glow.light = [0., strength, 0.];
        }
        lamps
    }
}

#[cfg(test)]
mod tests {
    use super::super::{portrait, thin::Rack};
    use super::*;

    // Exercise the integration hook too. Mesh reduction and contact tests
    // read the originals, while this compares the actual upload copy.
    fn check(slot: usize, step: usize, g: &Geometry, changed: bool) {
        let mut expected = g.vertices.clone();
        apply(slot, g, &mut expected);
        assert_eq!(expected != g.vertices, changed, "slot {slot}");
        for (raw, v) in g.vertices.iter().zip(&expected) {
            assert_eq!(*raw, Vertex { color: raw.color, ..*v });
            for (a, b) in raw.color.into_iter().zip(v.color) {
                assert!(b.is_finite());
                if a == 0. {
                    assert_eq!(a, b);
                } else {
                    assert!((0.64999..=1.30001).contains(&(b / a)));
                }
            }
        }
        let rack = Rack::new(slot, step, [Some(g)]);
        assert_eq!(rack.mesh.vertices, expected, "copy missing in Rack::new at slot {slot}");
        assert_eq!(rack.mesh.extra, g.extra);
        for lod in 0..wardrobe::LODS {
            let [start, end] = rack.list(slot, lod);
            assert!(end >= start && (end - start) % 3 == 0);
            assert!(
                rack.mesh.indices[start as usize..end as usize]
                    .iter()
                    .all(|&i| (i as usize) < expected.len())
            );
        }
    }

    #[test]
    fn rack_uses_the_rest_mesh_without_touching_skin_loads_or_knit() {
        for p in [Piece::Hair(1), Piece::Bag(0), Piece::Bottom(2), Piece::Top(1)] {
            check(p.index(), 1, &p.whole(), true);
        }
        for p in [
            Piece::Face(0),
            Piece::Hands(0),
            Piece::Bag(wardrobe::BARE),
            Piece::Load(0),
            Piece::Top(wardrobe::KNIT),
            Piece::Top(wardrobe::HOOD),
        ] {
            check(p.index(), 1, &p.whole(), false);
        }
    }

    #[test]
    fn portrait_hair_has_its_own_slot_even_under_a_hat() {
        let layer = |l| LAYERS.iter().position(|&v| v == l).unwrap();
        for heads in [0..super::super::faces::BARE, super::super::faces::BARE..HEADS] {
            let (i, hair) = heads.into_iter().find_map(|i| portrait::whole(i, Layer::Hair).map(|g| (i, g))).unwrap();
            let base = PIECES + i * LAYERS.len();
            check(base + layer(Layer::Hair), LAYERS.len(), hair, true);
            for (k, l) in LAYERS.into_iter().enumerate().filter(|&(_, l)| l != Layer::Hair) {
                if let Some(g) = portrait::whole(i, l) {
                    check(base + k, LAYERS.len(), g, false);
                }
            }
            let mut incomplete = hair.clone();
            incomplete.extra.retain(|e| e.name != "riderMark");
            let mut out = incomplete.vertices.clone();
            apply(base + layer(Layer::Hair), &incomplete, &mut out);
            assert_eq!(out, incomplete.vertices);
        }
    }

    #[test]
    fn platform_fill_follows_the_track_and_fades_at_doors_and_stairs() {
        let fill = PlatformFill {
            centre: [40., -12., 10.],
            along: [0., -1.],
            grade: 0.02,
            half: 60.,
        };
        let eye = [40., -10.4, 10.];
        let at = |d: f64, x: f64, y: f64| [40. + x, -12. + 0.02 * d + y, 10. - d];
        let plain = Lamps::default();
        let far = at(20., 4., 0.);
        let full = fill.light(plain, far, eye);
        assert_eq!(full.glow.light, [0., 0.36, 0.]);
        assert_eq!(full.glow.share, 0.);
        assert_eq!(fill.light(plain, at(12., 4., 0.), eye).glow.light[1], 0.18);
        assert_eq!(fill.light(plain, at(0., 12., 0.), eye), plain);
        assert_eq!(fill.light(plain, at(20., 4., 1.), eye), plain);
        assert_eq!(fill.light(plain, at(20., 15., 0.), eye), plain);
        assert_eq!(fill.light(plain, at(-61., 4., 0.), eye), plain);
        assert_eq!(PlatformFill::default().light(plain, far, eye), plain);
        assert_eq!(fill.light(Lamps { inside: 0.5, ..plain }, far, eye).glow.light[1], 0.18);
        let mut shared = plain;
        shared.glow.share = 1.;
        for existing in [
            shared,
            full,
            Lamps { power: -1., ..plain },
            Lamps {
                inside: 1.,
                power: 1.,
                ..plain
            },
        ] {
            assert_eq!(fill.light(existing, far, eye), existing);
        }
    }
}
