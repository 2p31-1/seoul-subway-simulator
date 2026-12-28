//! Replacement hardware for a single overhead line support. All dimensions
//! are in metres. The caller chooses the span, wire heights, side, style and
//! distance band. Use the existing part only if its replacement returns
//! false. A declined fitting contributes no geometry, even on one side of a pair.
//!
//! Pass the same Overhead as the span at this support. A post serving two
//! tracks takes one drop_post and two arms rooted on its opposite faces.
//! Replace the old root collars with the ones on the new arms. Keep the
//! mast, beam, offset frame for a second arm and the wire runs themselves.
//! Mount both collars on the straight section below any fork. Check the
//! offset frame against arm::mounting_heights before emitting it. Feed the
//! corrected wire coordinates to supports::feeder_frame_at under a bridge.
//! On a curved track use the actual chainage for each separate suspension.
//! Draw a group in the existing distance bands. Share the span centre so
//! that the clips and their parent support switch together. Mid is the
//! continuous silhouette, including past the reach of street furniture.
use super::catenary::{Overhead, overhead};
use super::geometry::Batch;
pub use super::props::Lod;
use crate::geom::{Geometry, LatheGeometry, v2};
use crate::material::Mat;
use std::sync::{Arc, LazyLock};

pub mod arm;
pub mod fittings;
pub mod supports;

const ZINC: u32 = 0xaab1ac;
const SHADE: u32 = 0x6d7776;
const STEEL: u32 = 0x89918e;

/// Visual families, selected from photographs at the particular site.
/// Tints and dimensions are estimates, not electrical specifications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glaze {
    /// Long dark rod. Bosan and Jeongwang.
    Ac,
    /// Red-brown long rod at Gyeyang.
    Airport,
    /// 용산 승강장의 밝은 장간애자.
    Pale,
    /// Specific alternating-shed high-speed type, where identified.
    Fast,
    /// Short grey rod of uncertain hue, e.g. backlit at Yongdap.
    Dc,
    /// Short ivory rod at Gangbyeon. Choose the messenger seat separately.
    Ivory,
    /// Fine light ribs at Oksu.
    Light,
    /// Short brown rod near Jichuk.
    Brown,
    /// Slender ribbed feeder suspension at Yeoju. Material uncertain.
    Polymer,
}

impl Glaze {
    pub fn dc(self) -> bool {
        matches!(self, Self::Dc | Self::Ivory | Self::Light | Self::Brown)
    }

    pub fn length(self, steep: bool) -> f64 {
        match self {
            Self::Ac | Self::Airport | Self::Pale => {
                if steep {
                    0.64
                } else {
                    0.70
                }
            }
            Self::Fast => 0.625,
            Self::Polymer => 0.84,
            _ => 0.45,
        }
    }

    pub fn radius(self) -> f64 {
        match self {
            Self::Ac | Self::Airport | Self::Pale => 0.078,
            Self::Fast => 0.0775,
            Self::Polymer => 0.065,
            _ => 0.070,
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Self::Ac => 0x4f4b4a,
            Self::Fast => 0x8aa7ab,
            Self::Airport => 0x6b4a3c,
            Self::Pale => 0xdedfd4,
            Self::Dc => 0x96958f,
            Self::Ivory => 0xd9d0b8,
            Self::Light => 0xb7b8b2,
            Self::Brown => 0x835f42,
            Self::Polymer => 0x504d4b,
        }
    }

    fn profile(self) -> &'static Pair {
        static AC: LazyLock<Pair> = LazyLock::new(|| long_rod(Glaze::Ac, 12));
        static FAST: LazyLock<Pair> = LazyLock::new(|| long_rod(Glaze::Fast, 13));
        static SHORT: LazyLock<Pair> = LazyLock::new(|| long_rod(Glaze::Dc, 7));
        static FINE: LazyLock<Pair> = LazyLock::new(|| long_rod(Glaze::Light, 9));
        static FEED: LazyLock<Pair> = LazyLock::new(|| long_rod(Glaze::Polymer, 16));
        match self {
            Self::Ac | Self::Airport | Self::Pale => &AC,
            Self::Fast => &FAST,
            Self::Polymer => &FEED,
            Self::Light => &FINE,
            _ => &SHORT,
        }
    }
}

struct Pair {
    near: Arc<Geometry>,
    mid: Arc<Geometry>,
}

impl Pair {
    fn mesh(&self, lod: Lod) -> &Arc<Geometry> {
        match lod {
            Lod::Near => &self.near,
            Lod::Mid => &self.mid,
        }
    }
}

// A centred unit length along +Y. Keep a real radius across all variants.
// The short conical shoulders leave the tube ends visible at each ferrule.
fn long_rod(glaze: Glaze, count: usize) -> Pair {
    let r = glaze.radius();
    // KSR2015A145, table 2 and fig. 2(b): T-mx has seven large sheds
    // interleaved with six smaller ones. Ferrule dimensions are estimates.
    let fast = glaze == Glaze::Fast;
    let hub = if fast { 0.026 } else { 0.036 };
    let pitch = 0.86 / count as f64;
    let mut section = vec![v2(0.029, -0.5), v2(hub, -0.45)];
    for i in 0..count {
        let y = -0.43 + pitch * i as f64;
        let lip = if fast && i % 2 == 1 { 0.0625 } else { r };
        section.extend([v2(if fast { hub } else { 0.032 }, y), v2(lip, y + 0.33 * pitch), v2(hub, y + 0.58 * pitch)]);
    }
    section.extend([v2(hub, 0.45), v2(0.029, 0.5)]);
    let distant = [v2(0.029, -0.5), v2(hub, -0.44), v2(r, -0.37), v2(r * 0.81, 0.), v2(r, 0.37), v2(hub, 0.44), v2(0.029, 0.5)];
    Pair { near: Arc::new(LatheGeometry(&section, &[7.]).bound()), mid: Arc::new(LatheGeometry(&distant, &[4.]).bound()) }
}

const PITCH: f64 = 0.146;

// A complete string costs one instance. The bell lips keep their diameter
// and spacing even on the short three-disc version seen above DC pairs.
fn bells(count: usize) -> Pair {
    let mut close = vec![v2(0.022, -0.5)];
    let mut distant = close.clone();
    for i in 0..count {
        let at = |r, f: f64| v2(r, (i as f64 + f) / count as f64 - 0.5);
        let lip = at(0.125, 0.19);
        let cap = at(0.022, 1.);
        close.extend([lip, at(0.118, 0.33), at(0.046, 0.58), at(0.041, 0.81), cap]);
        distant.extend([lip, at(0.046, 0.68), cap]);
    }
    Pair { near: Arc::new(LatheGeometry(&close, &[8.]).bound()), mid: Arc::new(LatheGeometry(&distant, &[4.]).bound()) }
}

static STRINGS: LazyLock<[Pair; 4]> = LazyLock::new(|| std::array::from_fn(|i| bells(i + 1)));

/// Coordinates in a section are `[lateral offset, height above the rail]`.
/// Batch applies the alignment and layout sign once, including on the return.
pub struct Site<'a> {
    pub b: &'a Batch,
    pub d: f64,
    pub lod: Lod,
}

impl Site<'_> {
    fn near(&self) -> bool {
        self.lod == Lod::Near
    }

    fn block(&self, [x, y]: [f64; 2], [w, h, l]: [f64; 3], color: u32) {
        self.b.box_(Mat::BASE, self.d, x, y, w, h, l, color);
    }

    fn tube(&self, [x, y]: [f64; 2], [u, v]: [f64; 2], r: f64, color: u32) {
        self.rod([self.d, x, y], [self.d, u, v], r, color);
    }

    fn rod(&self, [d, x, y]: [f64; 3], [end, u, v]: [f64; 3], r: f64, color: u32) {
        let a = self.b.coord(d, x, y);
        let b = self.b.coord(end, u, v);
        self.b.rod(Mat::BASE, a, b, r, color, if self.near() && r >= 0.015 { 0. } else { 2. * r });
    }

    fn spindle(&self, shape: &Pair, [x, y]: [f64; 2], [u, v]: [f64; 2], length: f64, tint: u32) {
        let angle = (x - u).atan2(v - y);
        self.b.place_r(shape.mesh(self.lod), Mat::BASE, self.d, (x + u) * 0.5, (y + v) * 0.5, 1., length, 1., tint, 0., 0., angle);
    }

    fn insulator(&self, a: [f64; 2], b: [f64; 2], glaze: Glaze) {
        let span = (b[0] - a[0]).hypot(b[1] - a[1]);
        // The supports reserve the entire fitting. A change of reach
        // affects the bare tube, never the distance between sheds.
        let length = glaze.length((span - glaze.length(true)).abs() < 1e-6);
        debug_assert!((length - span).abs() < 1e-6);
        self.spindle(glaze.profile(), a, b, length, glaze.color());
        if self.near() && glaze == Glaze::Fast {
            // Silver ferrules cover the first 30 mm inside the two pins.
            let along = |u: f64| [a[0] + u * (b[0] - a[0]), a[1] + u * (b[1] - a[1])];
            let t = 0.030 / length;
            self.tube(a, along(t), 0.033, 0xb4c5c6);
            self.tube(along(1. - t), b, 0.033, 0xb4c5c6);
        }
    }

    // From cable to suspension. Surplus height is taken by the metal links.
    fn discs(&self, a: [f64; 2], b: [f64; 2], n: usize, color: u32) {
        let distance = (b[0] - a[0]).hypot(b[1] - a[1]);
        let length = PITCH * n as f64;
        if !(1..=4).contains(&n) || !distance.is_finite() || distance + 1e-8 < length {
            return;
        }
        if distance > length + 1e-5 {
            let t = 0.5 * (1. - length / distance);
            let link = |u: f64| [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
            self.tube(a, link(t), 0.014, STEEL);
            self.tube(link(1. - t), b, 0.014, STEEL);
        }
        self.spindle(&STRINGS[n - 1], a, b, length, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v3;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    fn check_mesh(g: &Geometry, radius: f64, triangles: usize) {
        assert_eq!(g.triangles(), triangles);
        assert!(g.indices.iter().all(|&i| (i as usize) < g.vertices.len()));
        let mut outer = 0_f64;
        for v in &g.vertices {
            let p = v.p();
            assert!(p.y.abs() <= 0.5 && (v.n().length() - 1.).abs() < 1e-5);
            outer = outer.max(p.x.hypot(p.z));
        }
        assert!((outer - radius).abs() < 1e-6);
    }

    #[test]
    fn local_profiles_keep_their_shed_counts_and_diameters() {
        for (glaze, n) in [
            (Glaze::Ac, 12),
            (Glaze::Airport, 12),
            (Glaze::Dc, 7),
            (Glaze::Ivory, 7),
            (Glaze::Brown, 7),
            (Glaze::Light, 9),
            (Glaze::Polymer, 16),
        ] {
            let p = glaze.profile();
            check_mesh(&p.near, glaze.radius(), 14 * (3 * n + 3));
            check_mesh(&p.mid, glaze.radius(), 48);
            let peaks = p.near.vertices.iter().filter(|v| (v.p().z - glaze.radius()).abs() < 1e-6).count();
            // The seam duplicates the generator at azimuth zero.
            assert_eq!(peaks, 2 * n);
        }
        for (i, p) in STRINGS.iter().enumerate() {
            check_mesh(&p.near, 0.125, 80 * (i + 1));
            check_mesh(&p.mid, 0.125, 24 * (i + 1));
        }
    }

    #[test]
    fn high_speed_profile_alternates_two_lip_sizes() {
        let glaze = Glaze::Fast;
        let p = glaze.profile();
        for steep in [false, true] {
            assert_eq!(glaze.length(steep), 0.625);
        }
        check_mesh(&p.near, 0.0775, 588);
        check_mesh(&p.mid, 0.0775, 48);
        // Use just the first meridian, excluding the two end fittings.
        assert_eq!(p.near.vertices.len(), 8 * (13 * 3 + 4));
        for (i, rib) in p.near.vertices[2..41].chunks_exact(3).enumerate() {
            let diameter = if i % 2 == 0 { 0.155 } else { 0.125 };
            assert!((rib[1].p().z * 2. - diameter).abs() < 1e-6);
            for j in [0, 2] {
                assert!((rib[j].p().z * 2. - 0.052).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn insulator_axis_tracks_the_two_mounts_in_both_directions() {
        let scene = batch();
        let d = 370.;
        for turn in [None, Some([400., 3.8])] {
            for side in [-1., 1.] {
                for lod in [Lod::Near, Lod::Mid] {
                    for (x, y) in [(0.70, 0.), (0.512, 0.384)] {
                        let b = Batch::new(&scene.course, &scene.kit, "bracket").turned(turn);
                        let s = Site { b: &b, d, lod };
                        let a = [side * 2.7, 5.91];
                        let z = [a[0] - side * x, a[1] + y];
                        s.insulator(a, z, Glaze::Ac);
                        let pair = [a, z].map(|[u, v]| b.coord(d, u, v));
                        let draws = b.finish().draws;
                        assert_eq!(draws.len(), 1);
                        let matrix = draws[0].instances[0].matrix();
                        for (h, p) in [-0.5, 0.5].into_iter().zip(pair) {
                            let actual = *v3(0., h, 0.).apply_matrix4(matrix);
                            assert!(actual.distance_to(p) < 0.0002);
                        }
                    }
                }
            }
        }
    }

    fn wire(axis: f64, y: f64, top: f64, height: f64) -> Overhead {
        Overhead { axis, x: axis, y, top, feed: axis, height, return_x: 0., return_y: 0., paired: false }
    }

    #[test]
    fn a_low_beam_leaves_room_for_the_existing_hanger_only() {
        let scene = batch();
        for lod in [Lod::Near, Lod::Mid] {
            let b = Batch::new(&scene.course, &scene.kit, "low beam");
            let s = Site { b: &b, d: 370., lod };
            let p = wire(2., 4.60, 5.56, 6.02);
            assert!(!supports::underslung_feeder(&s, &p, 6.36, supports::Feeder::Ac));
            assert!(!supports::underslung_feeder(&s, &p, p.height + 0.693, supports::Feeder::Ac));
            assert!(!arm::cantilever(&s, &p, 0.1, p.top, 0., Glaze::Ac));
            assert!(!b.uses(Mat::BASE));
            assert!(supports::underslung_feeder(&s, &p, p.height + 0.694, supports::Feeder::Ac));
            let mut instances = 0;
            for draw in b.finish().draws {
                instances += draw.instances.len();
            }
            // Beam plate, string, link and cable clamp, plus two close fittings.
            assert_eq!(instances, if lod == Lod::Near { 6 } else { 4 });
        }
    }

    #[test]
    fn both_tracks_share_the_post_across_heights_and_lods() {
        let scene = batch();
        for (y, gap) in [(4.60, 0.20), (5.20, 0.96), (5.08, 1.40), (5.10, 1.40)] {
            let top = y + gap;
            let beam = top + 1.75;
            let mut near = usize::MAX;
            for (lod, limit) in [(Lod::Near, 4400), (Lod::Mid, 1050)] {
                let b = Batch::new(&scene.course, &scene.kit, "portal");
                let s = Site { b: &b, d: 370., lod };
                assert!(supports::drop_post(&s, 0., beam, y - 0.29, supports::Post::Straight));
                for sign in [-1., 1.] {
                    let axis = 2. * sign;
                    let wire = wire(axis, y, top, beam - 1.);
                    assert!(arm::cantilever(&s, &wire, sign * 0.1, beam, 1., Glaze::Ac));
                    assert!(supports::underslung_feeder(&s, &wire, beam, supports::Feeder::Ac));
                }
                let mut triangles = 0;
                let mut rods = 0;
                let mut strings = 0;
                for draw in b.finish().draws {
                    let Shape::Standard(g) = &draw.shape else { panic!() };
                    let n = draw.instances.len();
                    triangles += g.triangles() * n.max(1);
                    if Arc::ptr_eq(g, Glaze::Ac.profile().mesh(lod)) {
                        rods += n;
                    }
                    if Arc::ptr_eq(g, STRINGS[3].mesh(lod)) {
                        strings += n;
                    }
                }
                assert_eq!((rods, strings), (4, 2));
                assert!(triangles > 0 && triangles <= limit && triangles < near);
                near = triangles;
            }
        }
    }

    #[test]
    fn a_short_hanger_does_not_compress_the_bells() {
        let b = batch();
        let s = Site { b: &b, d: 315., lod: Lod::Near };
        let a = [1.2, 6.3];
        for (count, gap) in [(0, 1.), (5, 1.), (4, 0.583), (3, 0.34), (2, f64::NAN)] {
            s.discs(a, [a[0], a[1] + gap], count, STEEL);
        }
        assert!(!b.uses(Mat::BASE));
        for gap in [0.584, 0.91] {
            s.discs(a, [a[0], a[1] + gap], 4, STEEL);
        }
        let mut count = 0;
        for draw in b.finish().draws {
            let Shape::Standard(g) = &draw.shape else { panic!() };
            if Arc::ptr_eq(g, &STRINGS[3].near) {
                for ins in &draw.instances {
                    let m = ins.matrix();
                    let low = *v3(0., -0.5, 0.).apply_matrix4(m);
                    let high = *v3(0., 0.5, 0.).apply_matrix4(m);
                    assert!((high.y - low.y - 0.584).abs() < 1e-5);
                    count += 1;
                }
            }
        }
        assert_eq!(count, 2);
    }
}
