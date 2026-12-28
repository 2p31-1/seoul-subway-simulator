//! Keeps the bitmap of the interface: compares the list of drawing
//! operations with the last one and redraws only what changed.
use super::{
    layout::Tree,
    write::{Draw, Op, Radii, Writer, empty, inside, overlap, shrunk},
};
pub use super::write::{Glass, Shade};
use crate::canvas::{
    color::Color,
    ffi::{Matrix, Rect},
    surface::{Image, Paint, Path, Stroke, Surface},
};
use std::{
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
    thread::JoinHandle,
};

#[derive(Default)]
pub struct Painter {
    ops: Vec<Op>,
    /// Blurred rounded rectangles by position below the pixel, size, radius
    /// and blur.
    masks: Masks,
    /// More of them, made by another thread for a picture yet to come.
    coming: Option<JoinHandle<Masks>>,
    prints: Prints,
    tiles: Tiles,
    glass: Vec<Glass>,
    /// Controls from back to front with the visible device area.
    order: Vec<(usize, [i32; 4])>,
    scale: f64,
}
struct Mask {
    coverage: Vec<u8>,
    width: usize,
    height: usize,
    pad: i32,
    /// With the last colour, and whether the mask was inverted.
    tinted: Option<(Color, bool, Image)>,
    /// It was drawn, and not only made for later.
    shown: bool,
}
/// Bytes of shadows from which on those out of sight are dropped. That of a
/// large panel takes 10 MB on a phone, and as long as a frame to make.
const SHADOWS: usize = 8 << 20;

/// Changed pixels of the interface, for the renderer.
#[derive(Clone, Debug)]
pub struct Patch {
    /// Pixels of the whole interface.
    pub size: (u32, u32),
    /// Device pixels: left, top, right, bottom. The same as `size` when
    /// everything is new.
    pub rect: [i32; 4],
    /// Premultiplied RGBA of the rectangle, row by row.
    pub pixels: Vec<u8>,
    /// All frosted panels, from back to front.
    pub glass: Vec<Glass>,
}

impl Patch {
    /// The patch alone is enough to fill a new texture.
    pub fn full(&self) -> bool {
        self.rect == [0, 0, self.size.0 as i32, self.size.1 as i32]
    }
}

/// Premultiplied pixels of a rectangle, with another picture of the same
/// size behind them.
pub fn behind(under: &Surface, rect: [i32; 4], pixels: &mut [u8]) {
    let stride = under.width * 4;
    let wide = (rect[2] - rect[0]) as usize * 4;
    if wide == 0 {
        return;
    }
    for (i, row) in pixels.chunks_exact_mut(wide).enumerate() {
        let start = (rect[1] as usize + i) * stride + rect[0] as usize * 4;
        for (p, q) in row.chunks_exact_mut(4).zip(under.pixels()[start..start + wide].chunks_exact(4)) {
            if q[3] == 0 || p[3] == 255 {
                continue;
            }
            let rest = 255 - u32::from(p[3]);
            for (a, b) in p.iter_mut().zip(q) {
                *a += ((u32::from(*b) * rest + 127) / 255) as u8;
            }
        }
    }
}

/// A copy of a picture as it looks through frosted panels, with what it
/// hides of the scene below each of them.
pub fn veiled(under: &Surface, glass: &[Glass]) -> (Surface, Vec<Option<Arc<Shade>>>) {
    let mut shades = vec![None; glass.len()];
    let full = [0, 0, under.width as i32, under.height as i32];
    let mut s = Surface::new(under.width, under.height);
    s.pixels_mut().copy_from_slice(under.pixels());
    for (g, shade) in glass.iter().zip(&mut shades) {
        let Some(tile) = blurred(bounds(g), g.sigma, &s) else { continue };
        *shade = (overlap(bounds(g), full) == full).then(|| tile.shade.clone());
        let [x, y, w, h] = g.rect.map(f64::from);
        let mut outline = Path::default();
        outline.round_rect(Matrix::ONE, Rect { x, y, w, h }, [[f64::from(g.radius); 2]; 4]);
        s.save();
        s.clip(&outline, false);
        s.blend("copy");
        s.image_in(&tile.image, tile.area, 0);
        s.restore();
    }
    (s, shades)
}
/// Device pixels of a panel: left, top, right, bottom.
pub fn bounds(g: &Glass) -> [i32; 4] {
    let [x, y, w, h] = g.rect;
    [x.floor() as i32, y.floor() as i32, (x + w).ceil() as i32, (y + h).ceil() as i32]
}

/// Whether a box is under the pointer. For a browser that is no point but a
/// square of one point to the right and below, so that a box is found one point
/// before its left and upper edge. Of two which touch the later one gets it.
pub(crate) fn under([l, t, w, h]: [f32; 4], x: f32, y: f32) -> bool {
    x > l - 1. && y > t - 1. && x < l + w && y < t + h
}
/// Whether that square lies in one of the four pieces which a round corner cuts
/// from the box.
fn beside_corner([l, t, w, h]: [f32; 4], radius: f32, x: f32, y: f32) -> bool {
    let r = radius.min(w / 2.).min(h / 2.);
    let far = |low: f32, size: f32, at: f32| (low + r - at - 1.).max(at - low - size + r).max(0.);
    let (across, down) = (far(l, w, x), far(t, h, y));
    across * across + down * down > r * r
}

impl Painter {
    /// The next picture is drawn completely.
    pub fn reset(&mut self) {
        self.ops.clear();
    }
    pub fn glass(&self) -> &[Glass] {
        &self.glass
    }
    /// Topmost control under a point of the window, in the painted tree.
    pub fn hit<A>(&self, tree: &Tree<A>, x: f32, y: f32) -> Option<usize> {
        let at = [f64::from(x) * self.scale, f64::from(y) * self.scale];
        let mut found = self.order.iter().rev().filter(|(i, c)| {
            let inside = at[0] >= f64::from(c[0]) && at[1] >= f64::from(c[1]) && at[0] < f64::from(c[2]) && at[1] < f64::from(c[3]);
            let (n, area) = (&tree.nodes[*i], tree.nodes[*i].area());
            let ([l, t, w, h], [up, side]) = (area, n.style.reach);
            let near = up + side > 0. && under([l - side, t - up, w + 2. * side, h + 2. * up], x, y);
            inside && (near || under(area, x, y) && !beside_corner(area, n.style.radius, x, y))
        });
        found.next().map(|f| f.0)
    }
    /// Have the shadows of a picture made which is shown later. They take most
    /// of the time of a large panel.
    pub fn prepare<A>(&mut self, tree: &Tree<A>, scale: f64, size: [i32; 2]) {
        let mut w = Writer { tree, scale, ops: Vec::new(), glass: Vec::new(), clips: Vec::new(), fade: 1., limit: [0, 0, size[0], size[1]], order: Vec::new() };
        w.layer(0);
        let wanted = w.ops.iter().filter_map(|op| match &op.draw {
            Draw::Shadow(r, q, sh) if sh.blur != 0. => Some((cast(r, q, sh), sh.color)),
            _ => None,
        });
        let wanted: Vec<_> = wanted.filter(|((r, q, sigma), _)| !self.masks.contains_key(&place(r, q, *sigma))).collect();
        self.coming = Some(std::thread::spawn(move || {
            let mut masks = Masks::default();
            for ((r, q, sigma), color) in wanted {
                let mask = masks.entry(place(&r, &q, sigma)).or_insert_with(|| Mask::new(r, q, sigma));
                mask.tint(color, false);
            }
            masks
        }));
    }
    /// Redraw what changed. Returns the parts in device pixels: left, top,
    /// right, bottom.
    pub fn paint<A>(&mut self, tree: &Tree<A>, scale: f64, surface: &mut Surface) -> Vec<[i32; 4]> {
        let full = [0, 0, surface.width as i32, surface.height as i32];
        let mut w = Writer { tree, scale, ops: Vec::with_capacity(self.ops.len() + 16), glass: Vec::new(), clips: Vec::new(), fade: 1., limit: full, order: Vec::new() };
        w.layer(0);
        (self.glass, self.order, self.scale) = (w.glass, w.order, scale);
        let mut next = w.ops;
        for i in 0..next.len() {
            if matches!(next[i].draw, Draw::Backdrop(..)) {
                let mut h = DefaultHasher::new();
                let under = next[..i].iter().filter(|op| !empty(overlap(op.bounds, next[i].bounds)));
                under.for_each(|op| op.key.hash(&mut h));
                next[i].below = h.finish();
            }
        }
        let used: HashSet<(u64, u64)> = next.iter().filter(|op| op.below != 0).map(|op| (op.key, op.below)).collect();
        self.tiles.retain(|k, _| used.contains(k));
        self.prints.retain(|k, _| next.iter().any(|op| op.key == *k));
        let mut dirty = if self.ops.is_empty() { vec![full] } else { difference(&self.ops, &next) };
        self.ops = next;
        dirty.iter_mut().for_each(|d| *d = overlap(*d, full));
        dirty.retain(|d| !empty(*d));
        let dirty = joined(dirty);
        self.collect();
        for d in &dirty {
            self.redraw(*d, surface);
        }
        self.trim(SHADOWS);
        // The writer lists a panel with each backdrop.
        let veils = self.ops.iter().filter(|op| matches!(op.draw, Draw::Backdrop(..)));
        for (g, op) in self.glass.iter_mut().zip(veils) {
            if overlap(op.bounds, full) == full && let Some(Some(t)) = self.tiles.get(&(op.key, op.below)) {
                g.shade = Some(t.shade.clone());
            }
        }
        dirty
    }
    /// Take the shadows made ahead when they are ready, or wait for them when
    /// something new needs one: that is faster than to make it again.
    fn collect(&mut self) {
        let new = |op: &Op| match &op.draw {
            Draw::Shadow(r, q, sh) if sh.blur != 0. => {
                let (r, q, sigma) = cast(r, q, sh);
                !self.masks.contains_key(&place(&r, &q, sigma))
            }
            _ => false,
        };
        if self.coming.as_ref().is_some_and(|c| c.is_finished() || self.ops.iter().any(new)) {
            self.masks.extend(self.coming.take().and_then(|c| c.join().ok()).into_iter().flatten());
        }
    }
    /// Drop the shadows of what is no longer there when all of them take more
    /// than this.
    fn trim(&mut self, limit: usize) {
        let bytes = |m: &Mask| m.coverage.len() * if m.tinted.is_some() { 5 } else { 1 };
        if self.masks.values().map(bytes).sum::<usize>() <= limit {
            return;
        }
        let key = |op: &Op| match &op.draw {
            Draw::Shadow(r, q, sh) if sh.blur != 0. => Some(cast(r, q, sh)),
            Draw::Inset(r, q, sh) if sh.blur != 0. => Some(hole(r, q, sh)),
            _ => None,
        };
        let used: HashSet<[i32; 6]> = self.ops.iter().filter_map(key).map(|(r, q, sigma)| place(&r, &q, sigma)).collect();
        self.masks.retain(|k, m| !m.shown || used.contains(k));
    }
    fn redraw(&mut self, dirty: [i32; 4], surface: &mut Surface) {
        surface.save();
        let area = Rect { x: f64::from(dirty[0]), y: f64::from(dirty[1]), w: f64::from(dirty[2] - dirty[0]), h: f64::from(dirty[3] - dirty[1]) };
        surface.clip_rect(area);
        surface.clear(area);
        let (mut hidden, mut bare) = (0, true);
        for i in 0..self.ops.len() {
            let op = &self.ops[i];
            let nests = matches!(op.draw, Draw::Clip(..) | Draw::Fade(_));
            if hidden > 0 {
                hidden += i32::from(nests) - i32::from(matches!(op.draw, Draw::Pop));
                continue;
            }
            if empty(overlap(op.bounds, dirty)) && !matches!(op.draw, Draw::Pop) {
                hidden = i32::from(nests);
                continue;
            }
            // Nothing lies below the first one.
            let first = std::mem::take(&mut bare);
            if first
                && let Draw::Gradient(r, q, g) = &op.draw
                && op.matrix == Matrix::ONE
                && q.as_flattened().iter().all(|&v| v == 0.)
                && [r.x, r.y] == [0.; 2]
                && [r.w, r.h] == [surface.width as f64, surface.height as f64]
                && surface.wash(dirty, g)
            {
                continue;
            }
            draw(&mut self.masks, &mut self.tiles, &mut self.prints, op, surface);
        }
        surface.restore();
    }
}
type Masks = HashMap<[i32; 6], Mask>;
/// Pictures by the operation which draws them.
type Prints = HashMap<u64, Print>;
struct Print {
    image: Image,
    shade: Option<(Image, i32, i32)>,
}
/// Blurred backdrops by the operation and what lies below it. None where
/// that has a single colour.
type Tiles = HashMap<(u64, u64), Option<Tile>>;
struct Tile {
    image: Image,
    area: Rect,
    shade: Arc<Shade>,
}

fn draw(masks: &mut Masks, tiles: &mut Tiles, prints: &mut Prints, op: &Op, s: &mut Surface) {
    let m = op.matrix;
    let outline = |r: &Rect, q: &Radii| {
        let mut p = Path::default();
        if q.as_flattened().iter().all(|&v| v == 0.) {
            p.rect(Matrix::ONE, *r);
        } else {
            p.round_rect(Matrix::ONE, *r, *q);
        }
        p
    };
    match &op.draw {
        Draw::Clip(r, q) => {
            s.save();
            s.set_matrix(m);
            s.clip(&outline(r, q), false);
        }
        Draw::Fade(a) => {
            s.save();
            s.begin_layer(f64::from(*a));
        }
        Draw::Pop => s.restore_layer(),
        Draw::Fill(r, q, c) => {
            s.set_matrix(m);
            s.fill(&outline(r, q), &Paint::Solid(*c), false);
        }
        Draw::Gradient(r, q, g) => {
            s.set_matrix(m);
            s.fill(&outline(r, q), &Paint::Gradient(g.clone()), false);
        }
        Draw::Ring(r, q, r2, q2, c) => {
            s.set_matrix(m);
            let mut p = outline(r, q);
            if r2.w > 0. && r2.h > 0. {
                p.add(&outline(r2, q2), Matrix::ONE);
            }
            s.fill(&p, &Paint::Solid(*c), true);
        }
        Draw::Shadow(r, q, sh) => {
            s.save();
            s.set_matrix(m);
            // Shadows are not drawn below their own box.
            let mut p = Path::default();
            let far = f64::from(sh.blur + sh.spread.abs() + sh.x.abs() + sh.y.abs()) * 2. + 8.;
            p.rect(Matrix::ONE, inside(*r, [-far; 4]));
            p.add(&outline(r, q), Matrix::ONE);
            s.clip(&p, true);
            let (b, q, sigma) = cast(r, q, sh);
            if sh.blur == 0. {
                s.fill(&outline(&b, &q), &Paint::Solid(sh.color), false);
            } else {
                soft(masks, s, b, q, sigma, sh.color, false);
            }
            s.restore();
        }
        Draw::Inset(r, q, sh) => {
            s.save();
            s.set_matrix(m);
            s.clip(&outline(r, q), false);
            let (hole, q, sigma) = hole(r, q, sh);
            if sh.blur == 0. {
                let mut p = Path::default();
                p.rect(Matrix::ONE, inside(*r, [-100.; 4]));
                p.add(&outline(&hole, &q), Matrix::ONE);
                s.fill(&p, &Paint::Solid(sh.color), true);
            } else {
                soft(masks, s, hole, q, sigma, sh.color, true);
            }
            s.restore();
        }
        Draw::Text { shape, range, x, y, spacing, color, shadow } => {
            s.set_matrix(m);
            let k = m.det().abs().sqrt() as f32;
            let paint = |s: &mut Surface| {
                for run in &shape.runs {
                    let a = run.source.partition_point(|&i| i < range.start);
                    let b = run.source.partition_point(|&i| i < range.end);
                    s.glyphs(run, a..b, x - f64::from(shape.pen[range.start]), *y, |i| spacing * (i - range.start) as f64, *color);
                }
            };
            // Draw the shadow alone, by moving the text out of sight.
            if shadow.color.visible() {
                let away = f64::from(s.width as u32) * 4.;
                s.save();
                s.shadow(f64::from(shadow.x * k) + away, f64::from(shadow.y * k), f64::from(shadow.blur * k), shadow.color);
                s.set_matrix(Matrix::translate(-away, 0.).then(m));
                paint(s);
                s.restore();
            }
            paint(s);
        }
        Draw::Vector(v, shapes) => {
            s.set_matrix(m.then(*v));
            for shape in shapes.iter() {
                if let Some(c) = shape.fill {
                    s.fill(&shape.path, &Paint::Solid(c), false);
                }
                if let Some(p) = &shape.stroke {
                    // A dash of length zero still shows its round caps.
                    let ends = i32::from(!p.butt);
                    let stroke = Stroke { width: f64::from(p.width), cap: ends, join: ends, miter: 4., dash: p.dash.clone(), phase: 0. };
                    s.stroke(&shape.path, &Paint::Solid(p.color), &stroke);
                }
            }
        }
        Draw::Image { image, to, brightness, shadow, rough, .. } => {
            s.save();
            s.set_matrix(m);
            if *brightness != 1. || shadow.color.visible() {
                let p = prints.entry(op.key).or_insert_with(|| print(image, *to, *brightness, shadow));
                if let Some((shade, x, y)) = &p.shade {
                    s.stamp(shade, *x, *y);
                }
                s.image_in(&p.image, *to, 3);
            } else if *rough {
                unscaled(image, *to, s);
            } else {
                s.image_in(image, *to, 3);
            }
            s.restore();
        }
        Draw::Backdrop(r, q, sigma) => {
            let tile = tiles.entry((op.key, op.below)).or_insert_with(|| blurred(op.bounds, *sigma, s));
            let Some(tile) = tile else { return };
            s.save();
            s.set_matrix(m);
            s.clip(&outline(r, q), false);
            s.set_matrix(Matrix::ONE);
            s.blend("copy");
            s.image_in(&tile.image, tile.area, 0);
            s.restore();
        }
    }
}

/// A brighter picture with its shadow, which follows the opaque parts.
/// CoreGraphics also draws such shadows, but once in many thousand pictures
/// on several threads one had the colour of something else.
fn print(image: &Image, to: Rect, brightness: f32, shadow: &super::style::Shadow) -> Print {
    let (w, h) = (to.w.round().max(1.) as usize, to.h.round().max(1.) as usize);
    let mut t = Surface::new(w, h);
    t.image_in(image, Rect { x: 0., y: 0., w: w as f64, h: h as f64 }, 3);
    for p in t.pixels_mut().chunks_exact_mut(4) {
        for i in 0..3 {
            p[i] = (f32::from(p[i]) * brightness).round().min(f32::from(p[3])) as u8;
        }
    }
    let shade = shadow.color.visible().then(|| {
        let pad = (shadow.blur * 3.).ceil() + 1.;
        let at = [to.x + f64::from(shadow.x - pad), to.y + f64::from(shadow.y - pad)];
        let (x, y) = (at[0].floor(), at[1].floor());
        let place = Rect { x: at[0] - x + f64::from(pad), y: at[1] - y + f64::from(pad), ..to };
        let side = |v: f64| (v + 2. * f64::from(pad)).ceil() as usize + 1;
        let mut u = Surface::new(side(to.w), side(to.h));
        u.image_in(image, place, 3);
        let alpha: Vec<f32> = u.pixels().chunks_exact(4).map(|p| f32::from(p[3])).collect();
        let soft = gaussian(&alpha, u.width, u.height, shadow.blur);
        (Surface::tinted(u.width, u.height, &soft, shadow.color), x as i32, y as i32)
    });
    Print { image: t.image(), shade }
}

/// A picture whose size may miss its place by a pixel, as that of a canvas
/// does. Repeat the last pixels then, because stretching takes far longer.
fn unscaled(image: &Image, to: Rect, s: &mut Surface) {
    let (w, h) = (image.width() as f64, image.height() as f64);
    let (right, below) = (to.w - w, to.h - h);
    if !(0. ..=2.).contains(&right) || !(0. ..=2.).contains(&below) {
        return s.image_in(image, to, 0);
    }
    if right > 0. {
        s.image_part(image, Rect { x: w - 1., y: 0., w: 1., h }, Rect { x: to.x + w, y: to.y, w: right, h }, 0);
    }
    if below > 0. {
        s.image_part(image, Rect { x: 0., y: h - 1., w, h: 1. }, Rect { x: to.x, y: to.y + h, w, h: below }, 0);
    }
    s.image_in(image, Rect { w, h, ..to }, 0);
}

/// The picture below a backdrop, blurred. None for a single colour.
fn blurred(bounds: [i32; 4], sigma: f32, s: &Surface) -> Option<Tile> {
    let b = overlap(bounds, [0, 0, s.width as i32, s.height as i32]);
    if empty(b) {
        return None;
    }
    let (w, h) = ((b[2] - b[0]) as usize, (b[3] - b[1]) as usize);
    let width = s.width;
    let px = s.pixels();
    let at = |x: usize, y: usize| {
        let i = ((b[1] as usize + y) * width + b[0] as usize + x) * 4;
        &px[i..i + 4]
    };
    let first = at(0, 0);
    let row = |y: usize| &px[((b[1] as usize + y) * width + b[0] as usize) * 4..][..w * 4];
    if (0..h).all(|y| row(y).chunks_exact(4).all(|p| p == first)) {
        return None;
    }
    // A wide blur leaves nothing that a smaller picture would lose.
    let f = ((sigma / 3.) as usize).clamp(1, 8);
    let (sw, sh) = (w.div_ceil(f), h.div_ceil(f));
    let mut tile = vec![0u8; sw * sh * 4];
    for y in 0..sh {
        let rows = y * f..((y + 1) * f).min(h);
        let mut sums = vec![[0u32; 4]; sw];
        for j in rows.clone() {
            for (x, cells) in row(j).chunks(f * 4).enumerate() {
                for p in cells.chunks_exact(4) {
                    for k in 0..4 {
                        sums[x][k] += u32::from(p[k]);
                    }
                }
            }
        }
        for (x, sum) in sums.iter().enumerate() {
            let n = (rows.len() * (((x + 1) * f).min(w) - x * f)) as u32;
            for k in 0..4 {
                tile[(y * sw + x) * 4 + k] = ((sum[k] + n / 2) / n) as u8;
            }
        }
    }
    let alpha = tile.chunks_exact(4).map(|p| p[3]).collect();
    let shade = Arc::new(Shade { size: (sw as u32, sh as u32), step: f as u32, alpha });
    blur(&mut tile, sw, sh, sigma / f as f32);
    let mut t = Surface::new(sw, sh);
    t.pixels_mut().copy_from_slice(&tile);
    if f > 1 {
        let mut wide = Surface::new(w, h);
        wide.lay(&t, Rect { x: 0., y: 0., w: (sw * f) as f64, h: (sh * f) as f64 });
        t = wide;
    }
    let area = Rect { x: f64::from(b[0]), y: f64::from(b[1]), w: w as f64, h: h as f64 };
    Some(Tile { image: t.image(), area, shade })
}

/// The box which a shadow blurs, its radii and the standard deviation.
fn cast(r: &Rect, q: &Radii, sh: &super::style::Shadow) -> (Rect, Radii, f64) {
    let g = f64::from(sh.spread);
    let mut b = inside(*r, [-g; 4]);
    b.x += f64::from(sh.x);
    b.y += f64::from(sh.y);
    (b, q.map(|v| v.map(|v| if v > 0. { (v + g).max(0.) } else { 0. })), f64::from(sh.blur) / 2.)
}
/// The same for the light which a shadow inside a box leaves.
fn hole(r: &Rect, q: &Radii, sh: &super::style::Shadow) -> (Rect, Radii, f64) {
    let g = f64::from(sh.spread);
    let mut b = inside(*r, [g; 4]);
    b.x += f64::from(sh.x);
    b.y += f64::from(sh.y);
    (b, shrunk(*q, [g; 4]), f64::from(sh.blur) / 2.)
}
/// The key of a mask.
fn place(r: &Rect, q: &Radii, sigma: f64) -> [i32; 6] {
    [r.x - r.x.floor(), r.y - r.y.floor(), r.w, r.h, q[0][0], sigma].map(|v| (v * 64.).round() as i32)
}
impl Mask {
    fn new(r: Rect, q: Radii, sigma: f64) -> Self {
        let (coverage, width, height) = spread(Rect { x: r.x - r.x.floor(), y: r.y - r.y.floor(), ..r }, q, sigma, true);
        Mask { coverage, width, height, pad: (sigma * 3.).ceil() as i32 + 1, tinted: None, shown: false }
    }
    fn tint(&mut self, c: Color, inverse: bool) -> &Image {
        if self.tinted.as_ref().is_none_or(|t| t.0 != c || t.1 != inverse) {
            let image = if inverse {
                let flipped: Vec<u8> = self.coverage.iter().map(|v| 255 - v).collect();
                Surface::tinted(self.width, self.height, &flipped, c)
            } else {
                Surface::tinted(self.width, self.height, &self.coverage, c)
            };
            self.tinted = Some((c, inverse, image));
        }
        &self.tinted.as_ref().unwrap().2
    }
}
/// A rounded rectangle blurred by a Gaussian.
fn soft(masks: &mut Masks, s: &mut Surface, r: Rect, q: Radii, sigma: f64, c: Color, inverse: bool) {
    if masks.len() > 96 {
        masks.clear();
    }
    let mask = masks.entry(place(&r, &q, sigma)).or_insert_with(|| Mask::new(r, q, sigma));
    mask.shown = true;
    let (x, y) = (r.x.floor() as i32 - mask.pad, r.y.floor() as i32 - mask.pad);
    s.stamp(mask.tint(c, inverse), x, y);
}

/// Coverage of a blurred, rounded rectangle, with three times the blur and a
/// pixel around it.
fn spread(r: Rect, q: Radii, sigma: f64, quick: bool) -> (Vec<u8>, usize, usize) {
    let pad = (sigma * 3.).ceil() as usize + 1;
    // Between the corners all rows and columns are the same. Blur a smaller
    // rectangle and repeat its middle.
    let round = q.as_flattened().iter().fold(0f64, |a, &b| a.max(b));
    let keep = 2 * (2 * pad + round.ceil() as usize + 2);
    let spare = |v: f64| if quick { (v as usize).saturating_sub(keep) } else { 0 };
    let (across, down) = (spare(r.w), spare(r.h));
    let side = |v: f64| v.ceil().max(0.) as usize + 2 * pad + 1;
    let (w, h) = (side(r.w) - across, side(r.h) - down);
    let mut t = Surface::new(w, h);
    let mut p = Path::default();
    let at = Rect { x: r.x + pad as f64, y: r.y + pad as f64, w: r.w - across as f64, h: r.h - down as f64 };
    p.round_rect(Matrix::ONE, at, q);
    t.fill(&p, &Paint::Solid(Color::BLACK), false);
    let alpha: Vec<f32> = t.pixels().chunks_exact(4).map(|p| f32::from(p[3])).collect();
    (widened(&gaussian(&alpha, w, h, sigma as f32), w, h, across, down), w + across, h + down)
}
/// Repeat the column and the row in the middle.
fn widened(src: &[u8], w: usize, h: usize, across: usize, down: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity((w + across) * (h + down));
    for y in 0..h {
        let (left, right) = src[y * w..(y + 1) * w].split_at(w / 2);
        let start = out.len();
        out.extend_from_slice(left);
        out.resize(out.len() + across, right[0]);
        out.extend_from_slice(right);
        if y == h / 2 {
            for _ in 0..down {
                out.extend_from_within(start..start + w + across);
            }
        }
    }
    out
}

/// Wide kernels are three running averages, whose cost does not depend on
/// the width. They stay within one step of 255 of the exact result.
fn gaussian(src: &[f32], w: usize, h: usize, sigma: f32) -> Vec<u8> {
    if sigma >= 4. {
        let mut v = src.to_vec();
        // Two sizes whose combined variance is the wanted one.
        let ideal = (4. * sigma * sigma + 1.).sqrt();
        let low = ((ideal as usize - 1) | 1).max(1);
        let m = ((12. * sigma * sigma - (3 * low * low + 12 * low + 9) as f32) / -((4 * low + 4) as f32)).round().clamp(0., 3.) as usize;
        for i in 0..3 {
            let r = (if i < m { low } else { low + 2 }) / 2;
            average(&mut v, w, h, r);
        }
        return v.iter().map(|v| v.round().clamp(0., 255.) as u8).collect();
    }
    let n = (sigma * 3.).ceil() as usize;
    let kernel: Vec<f32> = (0..=n).map(|i| (-0.5 * (i as f32 / sigma).powi(2)).exp()).collect();
    let total = kernel[0] + 2. * kernel[1..].iter().sum::<f32>();
    let mut mid = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut v = src[y * w + x] * kernel[0];
            for (i, k) in kernel.iter().enumerate().skip(1) {
                if x >= i {
                    v += src[y * w + x - i] * k;
                }
                if x + i < w {
                    v += src[y * w + x + i] * k;
                }
            }
            mid[y * w + x] = v / total;
        }
    }
    let mut out = vec![0u8; w * h];
    let mut sum = vec![0f32; w];
    for y in 0..h {
        for (s, v) in sum.iter_mut().zip(&mid[y * w..]) {
            *s = v * kernel[0];
        }
        for (i, k) in kernel.iter().enumerate().skip(1) {
            for row in [y.checked_sub(i), Some(y + i).filter(|&r| r < h)].into_iter().flatten() {
                for (s, v) in sum.iter_mut().zip(&mid[row * w..]) {
                    *s += v * k;
                }
            }
        }
        for (o, s) in out[y * w..].iter_mut().zip(&sum) {
            *o = (s / total).round() as u8;
        }
    }
    out
}

/// Mean over 2r + 1 samples in both directions. Outside is empty.
fn average(v: &mut Vec<f32>, w: usize, h: usize, r: usize) {
    let k = 1. / (2 * r + 1) as f32;
    let mut out = vec![0f32; w * h];
    for y in 0..h {
        let row = &v[y * w..(y + 1) * w];
        let mut sum: f64 = row[..r.min(w)].iter().map(|&v| f64::from(v)).sum();
        for x in 0..w {
            if x + r < w {
                sum += f64::from(row[x + r]);
            }
            if x > r {
                sum -= f64::from(row[x - r - 1]);
            }
            out[y * w + x] = sum as f32 * k;
        }
    }
    let mut sum = vec![0f64; w];
    for row in out.chunks_exact(w).take(r) {
        sum.iter_mut().zip(row).for_each(|(s, v)| *s += f64::from(*v));
    }
    for y in 0..h {
        if y + r < h {
            sum.iter_mut().zip(&out[(y + r) * w..]).for_each(|(s, v)| *s += f64::from(*v));
        }
        if y > r {
            sum.iter_mut().zip(&out[(y - r - 1) * w..]).for_each(|(s, v)| *s -= f64::from(*v));
        }
        v[y * w..(y + 1) * w].iter_mut().zip(&sum).for_each(|(o, s)| *o = *s as f32 * k);
    }
}

/// Three box blurs of premultiplied pixels, with mirrored edges.
pub fn blur(px: &mut [u8], w: usize, h: usize, sigma: f32) {
    let ideal = ((12. * sigma * sigma / 3.) + 1.).sqrt();
    let r = ((ideal - 1.) / 2.).round().max(0.) as usize;
    if r == 0 {
        return;
    }
    let mut line = Vec::new();
    let mut pass = |px: &mut [u8], n: usize, start: usize, step: usize| {
        let mirror = |i: isize| {
            let n = n as isize;
            let m = i.rem_euclid(2 * n);
            (if m >= n { 2 * n - 1 - m } else { m }) as usize
        };
        let div = (2 * r + 1) as u32;
        line.clear();
        line.extend((0..n).map(|i| <[u8; 4]>::try_from(&px[start + i * step..start + i * step + 4]).unwrap()));
        let mut sum = [0u32; 4];
        for i in -(r as isize)..=r as isize {
            for k in 0..4 {
                sum[k] += u32::from(line[mirror(i)][k]);
            }
        }
        for i in 0..n {
            for k in 0..4 {
                px[start + i * step + k] = ((sum[k] + div / 2) / div) as u8;
            }
            let (a, b) = (line[mirror(i as isize - r as isize)], line[mirror((i + r + 1) as isize)]);
            for k in 0..4 {
                sum[k] = sum[k] + u32::from(b[k]) - u32::from(a[k]);
            }
        }
    };
    for _ in 0..3 {
        for y in 0..h {
            pass(px, w, y * w * 4, 4);
        }
        for x in 0..w {
            pass(px, h, x * 4, w * 4);
        }
    }
}

fn hull(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}
/// Merge rectangles while that costs little more than drawing them apart.
pub(crate) fn joined(mut list: Vec<[i32; 4]>) -> Vec<[i32; 4]> {
    let area = |r: [i32; 4]| i64::from(r[2] - r[0]) * i64::from(r[3] - r[1]);
    let mut i = 0;
    while i < list.len() {
        let close = (i + 1..list.len()).find(|&j| {
            let (a, b) = (list[i], list[j]);
            area(hull(a, b)) <= (area(a) + area(b)) * 5 / 4 + 4096
        });
        match close {
            Some(j) => {
                let other = list.swap_remove(j);
                list[i] = hull(list[i], other);
                // The larger one may now reach an earlier rectangle.
                i = 0;
            }
            None => i += 1,
        }
    }
    list
}
/// Bounds of everything which appears in only one of two lists, with the
/// backdrops which lie above such an operation.
fn difference(a: &[Op], b: &[Op]) -> Vec<[i32; 4]> {
    let same = |p: &(&Op, &Op)| p.0.key == p.1.key && p.0.below == p.1.below;
    let head = a.iter().zip(b).take_while(same).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(same).count();
    let (a, b) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    let mut count: HashMap<(u64, u64), i32> = HashMap::new();
    for op in a {
        *count.entry((op.key, op.below)).or_default() += 1;
    }
    for op in b {
        *count.entry((op.key, op.below)).or_default() -= 1;
    }
    let list = a.iter().chain(b).filter(|op| count[&(op.key, op.below)] != 0 && !empty(op.bounds));
    joined(list.map(|op| op.bounds).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distant_changes_are_drawn_apart() {
        let (left, right) = ([0, 900, 200, 1000], [2600, 900, 2800, 1000]);
        assert_eq!(joined(vec![left, right, [10, 910, 60, 950]]), [left, right]);
        assert_eq!(joined(vec![[0, 0, 100, 100], [90, 0, 200, 100]]), [[0, 0, 200, 100]]);
    }

    #[test]
    fn shadows_of_large_boxes_are_the_same_with_their_middle_left_out() {
        let boxes = [(0.25, 0.5, 700., 505.5, 48.), (0., 0., 901.3, 120., 9.), (0., 0.75, 60., 640., 30.), (0., 0., 420., 420., 0.)];
        for (x, y, w, h, round) in boxes {
            for sigma in [3., 15., 60.] {
                let make = |quick| spread(Rect { x, y, w, h }, [[round; 2]; 4], sigma, quick);
                let (all, quick) = (make(false), make(true));
                assert_eq!((all.1, all.2), (quick.1, quick.2));
                assert!(all.0 == quick.0, "{w}x{h} {sigma}");
            }
        }
    }

    /// One is on the screen, one was, and one is made for later.
    #[test]
    fn shadows_out_of_sight_are_dropped() {
        use super::super::style::Shadow;
        let square = [[0.; 2]; 4];
        let shadow = Shadow { blur: 8., y: 3., color: Color::BLACK, ..Shadow::NONE };
        let mut painter = Painter::default();
        let mut s = Surface::new(300, 300);
        for (side, shown, seen) in [(100., true, true), (110., true, false), (120., false, false)] {
            let r = Rect { x: 20., y: 20., w: side, h: side };
            let (b, q, sigma) = cast(&r, &square, &shadow);
            if shown {
                soft(&mut painter.masks, &mut s, b, q, sigma, shadow.color, false);
            } else {
                painter.masks.insert(place(&b, &q, sigma), Mask::new(b, q, sigma));
            }
            if seen {
                painter.ops.push(Op { draw: Draw::Shadow(r, square, shadow), bounds: [0, 0, 300, 300], matrix: Matrix::ONE, key: 1, below: 0 });
            }
        }
        painter.trim(1 << 20);
        assert_eq!(painter.masks.len(), 3, "a few small ones stay");
        painter.trim(0);
        let mut left: Vec<i32> = painter.masks.keys().map(|k| k[2] / 64).collect();
        left.sort();
        assert_eq!(left, [100, 120]);
    }

    #[test]
    fn washes_look_like_other_gradients() {
        use crate::canvas::{color::css, surface::Gradient};
        let (w, h) = (603, 1311);
        let far = |x: f64, y: f64| [x, y, -1.];
        for (from, to) in [(far(0., 0.), far(603., 0.)), (far(301.5, 0.), far(301.5, 1311.)), (far(0., 0.), far(603., 1311.))] {
            let c = css("#030812a8");
            let stops = vec![(0., c.alpha(0.)), (0.4, c.alpha(0.)), (1., c)];
            let g = Gradient { from, to, stops, premultiplied: true, matrix: Matrix::ONE };
            for part in [[0, 0, w, h], [20, 700, 600, 1300]] {
                let (mut a, mut b) = (Surface::new(w as usize, h as usize), Surface::new(w as usize, h as usize));
                let straight = from[0] == to[0] || from[1] == to[1];
                assert_eq!(a.wash(part, &g), straight);
                if !straight {
                    continue;
                }
                let mut all = Path::default();
                all.rect(Matrix::ONE, Rect { x: 0., y: 0., w: f64::from(w), h: f64::from(h) });
                let [l, t, r, u] = part.map(f64::from);
                b.clip_rect(Rect { x: l, y: t, w: r - l, h: u - t });
                b.fill(&all, &Paint::Gradient(Arc::new(g.clone())), false);
                assert!(b.pixels().iter().any(|&v| v > 100));
                // CoreGraphics dithers.
                assert!(a.pixels().iter().zip(b.pixels()).all(|(a, b)| a.abs_diff(*b) <= 1));
            }
        }
    }

    #[test]
    fn fast_shadows_match_the_exact_kernel() {
        let (w, h) = (90, 70);
        let src: Vec<f32> = (0..w * h)
            .map(|i| if (30..60).contains(&(i % w)) && (25..45).contains(&(i / w)) { 255. } else { 0. })
            .collect();
        for sigma in [4f32, 6.5, 9.] {
            let fast = gaussian(&src, w, h, sigma);
            for (x, y) in [(45, 35), (30, 35), (45, 20), (24, 24), (60, 46)] {
                let mut exact = (0., 0.);
                for j in 0..h {
                    for i in 0..w {
                        let d = ((i as f32 - x as f32).powi(2) + (j as f32 - y as f32).powi(2)) / (2. * sigma * sigma);
                        exact.0 += src[j * w + i] * (-d).exp();
                        exact.1 += (-d).exp();
                    }
                }
                let exact = exact.0 / (2. * std::f32::consts::PI * sigma * sigma);
                let got = f32::from(fast[y * w + x]);
                assert!((got - exact).abs() < 4., "{sigma} {x},{y}: {got} for {exact}");
            }
        }
    }
}

