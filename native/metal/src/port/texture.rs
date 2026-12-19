//! Textures as descriptions; the pixels are made when the texture is.
use crate::canvas::Canvas;
use crate::geom::{Matrix3, Vector2, v2};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrap {
    Clamp,
    Repeat,
    Mirror,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Nearest,
    Linear,
    NearestMipNearest,
    LinearMipNearest,
    NearestMipLinear,
    LinearMipLinear,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Rgba8,
    R8,
    Rg8,
    Rgba16Float,
    Rgba32Float,
    R32Float,
}
#[derive(Clone, Debug)]
pub enum Image {
    /// Below `public/`: jpg, png, webp or hdr.
    File(String),
    Canvas(Arc<Canvas>),
    /// The first row is at v = 0 unless `flip_y`.
    Pixels { format: Format, width: u32, height: u32, data: Arc<Vec<u8>> },
    /// Drawn by a pass of the renderer, such as the river mirror.
    Target(&'static str),
}

#[derive(Clone, Debug)]
pub struct Texture {
    /// Tells textures apart; copies of one image have their own.
    pub id: u64,
    pub image: Image,
    /// Colours rather than plain numbers.
    pub srgb: bool,
    /// s and t.
    pub wrap: [Wrap; 2],
    pub mag: Filter,
    pub min: Filter,
    pub anisotropy: f64,
    pub flip_y: bool,
    pub mipmaps: bool,
    pub premultiply: bool,
    /// Which set of texture coordinates.
    pub channel: u32,
    pub offset: Vector2,
    pub repeat: Vector2,
    pub center: Vector2,
    pub rotation: f64,
    /// A matrix given whole, in place of the one from the four values above.
    pub fixed: Option<Matrix3>,
}
impl PartialEq for Texture {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
fn next() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
impl Texture {
    /// With the defaults of `T.Texture`.
    pub fn new(image: Image) -> Self {
        Self {
            id: next(),
            image,
            srgb: false,
            wrap: [Wrap::Clamp; 2],
            mag: Filter::Linear,
            min: Filter::LinearMipLinear,
            anisotropy: 1.,
            flip_y: true,
            mipmaps: true,
            premultiply: false,
            channel: 0,
            offset: v2(0., 0.),
            repeat: v2(1., 1.),
            center: v2(0., 0.),
            rotation: 0.,
            fixed: None,
        }
    }
    pub fn file(path: &str) -> Self {
        Self::new(Image::File(path.into()))
    }
    pub fn canvas(canvas: Canvas) -> Self {
        Self::new(Image::Canvas(Arc::new(canvas)))
    }
    /// With the defaults of `T.DataTexture`.
    pub fn pixels(data: Vec<u8>, width: u32, height: u32, format: Format) -> Self {
        Self {
            mag: Filter::Nearest,
            min: Filter::Nearest,
            mipmaps: false,
            flip_y: false,
            ..Self::new(Image::Pixels { format, width, height, data: Arc::new(data) })
        }
    }
    /// `texture.clone()`: the same image with settings of its own.
    pub fn copy(&self) -> Self {
        Self { id: next(), ..self.clone() }
    }
    pub fn repeating(mut self) -> Self {
        self.wrap = [Wrap::Repeat; 2];
        self
    }
    /// `uvTransform`.
    pub fn matrix(&self) -> Matrix3 {
        if let Some(m) = self.fixed {
            return m;
        }
        let (o, r, c) = (self.offset, self.repeat, self.center);
        *Matrix3::default().set_uv_transform(o.x, o.y, r.x, r.y, self.rotation, c.x, c.y)
    }
}
