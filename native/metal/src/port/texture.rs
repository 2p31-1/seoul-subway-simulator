//! Textures as descriptions; the pixels are made when the texture is.
use crate::canvas::Canvas;
use crate::geom::{Matrix3, Vector2, v2};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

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
enum Held {
    /// Not drawn yet: most maps of a table of materials are never on a surface.
    Later(Box<dyn FnOnce() -> Canvas + Send>),
    Here(Arc<Vec<u8>>),
    Gone,
}
/// A canvas. Its pixels are needed until the renderer has uploaded
/// them, and would otherwise stay in memory twice.
pub struct Drawing {
    pub width: usize,
    pub height: usize,
    pixels: Mutex<Held>,
    /// Other textures may ask for the same pixels later.
    shared: AtomicBool,
}
impl Drawing {
    fn new(c: Canvas) -> Self {
        Self { width: c.width, height: c.height, pixels: Mutex::new(Held::Here(c.pixels.into())), shared: false.into() }
    }
    fn held(&self) -> MutexGuard<'_, Held> {
        self.pixels.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// None once they have been dropped. Draws them if that has not been done.
    pub fn pixels(&self) -> Option<Arc<Vec<u8>>> {
        let mut held = self.held();
        if matches!(*held, Held::Later(_))
            && let Held::Later(draw) = std::mem::replace(&mut *held, Held::Gone)
        {
            let c = draw();
            assert_eq!((c.width, c.height), (self.width, self.height), "a picture of another size");
            *held = Held::Here(c.pixels.into());
        }
        if let Held::Here(pixels) = &*held { Some(pixels.clone()) } else { None }
    }
    /// The renderer has the pixels, and keeps them as long as this exists.
    pub fn uploaded(&self) {
        if !self.shared.load(Ordering::Relaxed) {
            *self.held() = Held::Gone;
        }
    }
}
impl std::fmt::Debug for Drawing {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Drawing({} x {})", self.width, self.height)
    }
}

/// Colours in ASTC blocks, which every Apple GPU reads as they are.
#[derive(Clone, Copy, Debug)]
pub struct Baked {
    /// Texels along the side of a block.
    pub block: u32,
    pub width: u32,
    pub height: u32,
    /// From the full size down to a single texel.
    pub levels: u32,
    pub data: &'static [u8],
}
impl Baked {
    /// Size in blocks and bytes of each level.
    pub fn sizes(&self) -> impl Iterator<Item = [u32; 2]> {
        let Self { block, width, height, levels, .. } = *self;
        (0..levels).map(move |i| [width, height].map(|v| (v >> i).max(1).div_ceil(block)))
    }
}

#[derive(Clone, Debug)]
pub enum Image {
    /// Below `native/assets/`: jpg, png, webp or hdr.
    File(String),
    Canvas(Arc<Drawing>),
    /// The first row is at v = 0 unless `flip_y`.
    Pixels { format: Format, width: u32, height: u32, data: Arc<Vec<u8>> },
    /// Comes compressed with every smaller size of it, the first row at v = 0.
    Baked(Baked),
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
    pub fn baked(picture: Baked) -> Self {
        Self { srgb: true, flip_y: false, ..Self::new(Image::Baked(picture)) }
    }
    pub fn canvas(canvas: Canvas) -> Self {
        Self::new(Image::Canvas(Arc::new(Drawing::new(canvas))))
    }
    /// Drawn when the pixels are first asked for, see `Surfaces::draw_maps`.
    pub fn later(width: usize, height: usize, draw: impl FnOnce() -> Canvas + Send + 'static) -> Self {
        Self::new(Image::Canvas(Arc::new(Drawing { width, height, pixels: Mutex::new(Held::Later(Box::new(draw))), shared: false.into() })))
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
        if let Image::Canvas(c) = &self.image {
            c.shared.store(true, Ordering::Relaxed);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_are_dropped_after_the_upload_unless_they_are_shared() {
        let drawing = || Canvas { width: 1, height: 1, pixels: vec![1, 2, 3, 4] };
        let pixels = |t: &Texture| if let Image::Canvas(c) = &t.image { c.pixels() } else { panic!() };
        let upload = |t: &Texture| if let Image::Canvas(c) = &t.image { c.uploaded() } else { panic!() };
        let own = Texture::canvas(drawing());
        assert_eq!(*pixels(&own).unwrap(), [1, 2, 3, 4]);
        upload(&own);
        assert!(pixels(&own).is_none());
        let poster = Texture::canvas(drawing());
        let copy = poster.copy();
        upload(&copy);
        assert!(pixels(&copy).is_some() && pixels(&poster.copy()).is_some());
    }
}
