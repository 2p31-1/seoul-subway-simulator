//! Data maps for generated materials. Keep their texel grids aligned with
//! the colour map without touching its pixels or forcing a deferred canvas.
use crate::texture::{Filter, Format, Texture};
use std::sync::Arc;

/// Sample the relief in source row order, at UVs strictly inside (0, 1).
/// `slope` returns rise over run along a row and down a column respectively.
/// Average the four slopes before normalizing so that opposite edges of a
/// narrow joint cancel when they fall inside the same output texel.
pub(in crate::scene) fn normal(source: &Texture, width: u32, height: u32, slope: impl Fn(f64, f64) -> [f64; 2]) -> Arc<Texture> {
    assert!(width > 0 && height > 0);
    let (du, dv) = (1. / f64::from(width), 1. / f64::from(height));
    // The tangent-space normal points downhill. When rows are flipped on
    // upload, increasing source row number means decreasing texture V.
    let sign = if source.flip_y { 1. } else { -1. };
    let pack = |n: f64| ((n + 1.) * 127.5).round() as u8;
    let mut bytes = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        let rows = [(f64::from(y) + 0.25) * dv, (f64::from(y) + 0.75) * dv];
        for x in 0..width {
            let mut dx = 0.;
            let mut dy = 0.;
            for u in [(f64::from(x) + 0.25) * du, (f64::from(x) + 0.75) * du] {
                for v in rows {
                    let [sx, sy] = slope(u, v);
                    dx += sx;
                    dy += sy;
                }
            }
            // [-dx/4, +/-dy/4, 1] normalized, without a second image buffer.
            let inv = (dx * dx + dy * dy + 16.).sqrt().recip();
            bytes.extend_from_slice(&[pack(-dx * inv), pack(sign * dy * inv), pack(4. * inv), 255]);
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
}
