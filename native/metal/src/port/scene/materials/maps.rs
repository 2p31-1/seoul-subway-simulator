//! Data maps for generated materials. Keep their texel grids aligned with
//! the colour map without touching its pixels or forcing a deferred canvas.
use crate::texture::{Filter, Format, Texture};
use std::sync::Arc;

/// Sample the relief in source row order, at UVs strictly inside (0, 1).
/// `slope` returns rise over run along a row and down a column respectively.
/// Average the four slopes before normalizing so that opposite edges of a
/// narrow joint cancel when they fall inside the same output texel.
pub(in crate::scene) fn normal(source: &Texture, width: u32, height: u32, slope: impl Fn(f64, f64) -> [f64; 2]) -> Arc<Texture> {
    // The tangent-space normal points downhill. When rows are flipped on
    // upload, increasing source row number means decreasing texture V.
    let sign = if source.flip_y { 1. } else { -1. };
    let pack = |n: f64| ((n + 1.) * 127.5).round() as u8;
    sampled::<2>(source, width, height, slope, |[dx, dy]| {
        let inv = (dx * dx + dy * dy + 1.).sqrt().recip();
        [pack(-dx * inv), pack(sign * dy * inv), pack(inv), 255]
    })
}

/// G multiplies the existing dry roughness. White preserves its value even
/// when a map is removed for low quality. Limit localized polishing before
/// integrating the texel so a thin streak cannot turn a patch into a mirror.
pub(in crate::scene) fn roughness(source: &Texture, width: u32, height: u32, gain: impl Fn(f64, f64) -> f64) -> Arc<Texture> {
    let bounded = |u, v| {
        let g = gain(u, v);
        [if g.is_finite() { g.clamp(0.96, 1.) } else { 1. }]
    };
    sampled::<1>(source, width, height, bounded, |[g]| [255, (g * 255.).round() as u8, 255, 255])
}

/// Both maps use the same four locations and UV transform. Accumulate in
/// linear space directly into the final image without a supersampled buffer.
fn sampled<const N: usize>(
    source: &Texture,
    width: u32,
    height: u32,
    sample: impl Fn(f64, f64) -> [f64; N],
    encode: impl Fn([f64; N]) -> [u8; 4],
) -> Arc<Texture> {
    assert!(width > 0 && height > 0);
    let (du, dv) = (1. / f64::from(width), 1. / f64::from(height));
    let mut bytes = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        let rows = [(f64::from(y) + 0.25) * dv, (f64::from(y) + 0.75) * dv];
        for x in 0..width {
            let mut sum = [0.; N];
            for u in [(f64::from(x) + 0.25) * du, (f64::from(x) + 0.75) * du] {
                for v in rows {
                    for (s, value) in sum.iter_mut().zip(sample(u, v)) {
                        *s += value;
                    }
                }
            }
            bytes.extend_from_slice(&encode(sum.map(|s| s * 0.25)));
        }
    }
    Arc::new(Texture {
        channel: source.channel,
        wrap: source.wrap,
        flip_y: source.flip_y,
        repeat: source.repeat,
        offset: source.offset,
        rotation: source.rotation,
        center: source.center,
        fixed: source.fixed,
        mag: Filter::Linear,
        min: Filter::LinearMipLinear,
        mipmaps: true,
        anisotropy: 4.,
        ..Texture::pixels(bytes, width, height, Format::Rgba8)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v2;
    use crate::texture::Image;

    fn data(texture: &Texture, size: [u32; 2]) -> &[u8] {
        let Image::Pixels { format: Format::Rgba8, width, height, data } = &texture.image else {
            panic!("expected linear RGBA");
        };
        assert_eq!([*width, *height], size);
        assert_eq!(data.len(), *width as usize * *height as usize * 4);
        data.as_slice()
    }

    #[test]
    fn normal_preserves_uv_and_uses_linear_mips_without_reading_colour() {
        let mut source = Texture::later(16, 32, || panic!("colour should stay deferred")).repeating();
        source.srgb = true;
        source.repeat = v2(0.5, 2.);
        source.offset = v2(0.25, -0.125);
        source.center = v2(0.5, 0.5);
        source.rotation = 0.1;
        source.channel = 1;
        let n = normal(&source, 4, 8, |_, _| [0., 0.]);
        assert_ne!(source.id, n.id);
        assert!(n.mipmaps && !n.srgb && !n.premultiply);
        assert_eq!((n.mag, n.min, n.anisotropy), (Filter::Linear, Filter::LinearMipLinear, 4.));
        assert_eq!((n.channel, n.wrap, n.flip_y), (source.channel, source.wrap, source.flip_y));
        assert_eq!(n.matrix().elements, source.matrix().elements);
        assert!(data(&n, [4, 8]).chunks_exact(4).all(|p| p == [128, 128, 255, 255]));
    }

    #[test]
    fn downhill_normal_respects_the_source_row_direction() {
        for flip_y in [false, true] {
            let source = Texture { flip_y, ..Texture::pixels(vec![0; 4], 1, 1, Format::Rgba8) };
            let n = normal(&source, 1, 1, |_, _| [0.5, 0.25]);
            let p = data(&n, [1, 1]);
            let [x, y, z] = [p[0], p[1], p[2]].map(|b| f64::from(b) / 127.5 - 1.);
            assert!((x * x + y * y + z * z - 1.).abs() < 0.014);
            assert!(z > 0. && (x / z + 0.5).abs() < 0.008);
            assert!((y / z - if flip_y { 0.25 } else { -0.25 }).abs() < 0.008);
        }
    }

    #[test]
    fn the_four_source_centres_share_one_texel_even_at_the_wrap() {
        let source = Texture::pixels(vec![0; 16], 4, 4, Format::R8).repeating();
        let n = normal(&source, 2, 2, |u, v| {
            assert_eq!((u * 4.).fract(), 0.5);
            assert_eq!((v * 4.).fract(), 0.5);
            let edge = |t| {
                if t < 0.25 {
                    -1.
                } else if t > 0.75 {
                    1.
                } else {
                    0.
                }
            };
            [edge(u), edge(v)]
        });
        let pixels = data(&n, [2, 2]);
        for (i, p) in pixels.chunks_exact(4).enumerate() {
            assert_eq!(p[0] > 128, i % 2 == 0);
            assert_eq!(p[1] > 128, i < 2);
            assert_eq!(p[2], ((1. + 1. / 1.5_f64.sqrt()) * 127.5).round() as u8);
        }
        let flat = normal(&source, 1, 1, |u, v| [u - 0.5, v - 0.5]);
        assert_eq!(data(&flat, [1, 1]), [128, 128, 255, 255]);
    }

    #[test]
    fn roughness_green_preserves_white_and_limits_polishing_before_filtering() {
        let source = Texture::pixels(vec![0; 16], 4, 4, Format::R8).repeating();
        let r = roughness(&source, 2, 2, |u, v| {
            if u < 0.5 && v < 0.5 {
                1.
            } else if u < 0.5 {
                f64::NAN
            } else if v < 0.5 || (u > 0.75 && v > 0.75) {
                0.
            } else {
                1.1
            }
        });
        let p = data(&r, [2, 2]);
        // One of four low samples gives .99 instead of clamping the mean.
        assert_eq!([p[1], p[5], p[9], p[13]], [255, 245, 255, 252]);
        assert!(p.chunks_exact(4).all(|px| [px[0], px[2], px[3]] == [255; 3]));
        assert_eq!(0.84 * (f64::from(p[1]) / 255.), 0.84);
    }

    #[test]
    fn roughness_and_normal_share_phase_without_reusing_the_same_texture_id() {
        for flip_y in [false, true] {
            let source = Texture { flip_y, srgb: true, repeat: v2(2., 0.5), ..Texture::later(8, 4, || panic!()).repeating() };
            let edge = |u: f64, v: f64| u < 0.125 || u > 0.875 || v < 0.25;
            let n = normal(&source, 4, 2, |u, v| [if edge(u, v) { 0.4 } else { 0. }, 0.]);
            let r = roughness(&source, 4, 2, |u, v| if edge(u, v) { 0.98 } else { 1. });
            assert_ne!(r.id, n.id);
            assert_ne!(r.id, source.id);
            assert_eq!(r.matrix().elements, n.matrix().elements);
            assert_eq!((r.channel, r.wrap, r.flip_y), (n.channel, n.wrap, n.flip_y));
            assert_eq!((r.min, r.mag, r.anisotropy), (Filter::LinearMipLinear, Filter::Linear, 4.));
            assert!(r.mipmaps && !r.srgb && !r.premultiply);
            let (rp, np) = (data(&r, [4, 2]), data(&n, [4, 2]));
            for (r, n) in rp.chunks_exact(4).zip(np.chunks_exact(4)) {
                assert_eq!(r[1] < 255, n[0] < 128);
            }
            assert_eq!(rp[1], rp[13]);
            assert_eq!(rp[17], rp[29]);
            assert_ne!(rp[1], rp[17]);
        }
    }
}
