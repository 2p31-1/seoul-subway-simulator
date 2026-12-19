//! The page together with its bitmap, pictures and canvases.
use super::{
    css::Viewport,
    dom::{Change, Id},
    page::Page,
    paint::{Glass, Painter},
};
use crate::canvas::{
    context::{Context, Resources, draw_to},
    ffi::Matrix,
    surface::{Image, Path, Surface},
};
use std::{cell::RefCell, collections::HashMap, path::PathBuf};

/// What changed on the interface bitmap. It can cross threads: the page
/// lives with the script engine, the texture with the renderer.
#[derive(Clone, Debug)]
pub struct Patch {
    pub size: (u32, u32),
    /// Left, top, right and bottom in device pixels. Empty when only the
    /// glass panels differ.
    pub rect: [i32; 4],
    /// Premultiplied RGBA of the rectangle, row after row.
    pub pixels: Vec<u8>,
    pub glass: Vec<Glass>,
}
impl Patch {
    /// The patch alone is enough to fill a new texture.
    pub fn full(&self) -> bool {
        self.rect == [0, 0, self.size.0 as i32, self.size.1 as i32]
    }
}
/// Paint the view of this thread. None when nothing changed.
pub fn patch() -> Option<Patch> {
    with(View::patch)
}

pub struct View {
    pub page: Page,
    /// Device pixels per CSS pixel.
    pub scale: f64,
    pub surface: Surface,
    painter: Painter,
    /// Canvas contexts with a counter of their changes.
    pub contexts: HashMap<u32, (Context, u64)>,
    pub canvas_of: HashMap<Id, u32>,
    paths: HashMap<u32, Path>,
    files: HashMap<String, Option<Image>>,
    sources: HashMap<Id, String>,
    /// Images by the number the canvas code uses for them.
    handles: Vec<Id>,
    sizes: HashMap<Id, [f32; 2]>,
    sent: Vec<Glass>,
    /// Painted, but not yet handed out by `patch`.
    unsent: Option<[i32; 4]>,
    root: PathBuf,
    opened: std::time::Instant,
}

/// Canvas contexts count up from one. Images use their own range.
const IMAGES: u32 = 1 << 30;

thread_local! {
    static VIEW: RefCell<Option<View>> = const { RefCell::new(None) };
}
/// The view of this thread, which scripts and the application share.
pub fn with<R>(f: impl FnOnce(&mut View) -> R) -> R {
    VIEW.with_borrow_mut(|v| f(v.as_mut().expect("the interface is not open")))
}
pub fn open(view: View) {
    VIEW.set(Some(view));
}

impl View {
    /// `root` is the directory of the web build's public files.
    pub fn new(width: u32, height: u32, scale: f64, coarse: bool, root: PathBuf) -> Self {
        let mut page = Page::new(viewport(width, height, scale, coarse, [0.; 4]));
        page.add_style(OWN, "");
        Self {
            page,
            scale,
            surface: Surface::new(width as usize, height as usize),
            painter: Painter::default(),
            contexts: HashMap::new(),
            canvas_of: HashMap::new(),
            paths: HashMap::new(),
            files: HashMap::new(),
            sources: HashMap::new(),
            handles: Vec::new(),
            sizes: HashMap::new(),
            sent: Vec::new(),
            unsent: None,
            root,
            opened: std::time::Instant::now(),
        }
    }
    pub fn resize(&mut self, width: u32, height: u32, scale: f64, coarse: bool, insets: [f32; 4]) {
        self.page.resize(viewport(width, height, scale, coarse, insets));
        if (self.surface.width, self.surface.height) != (width as usize, height as usize) || self.scale != scale {
            self.scale = scale;
            self.surface = Surface::new(width as usize, height as usize);
            self.painter.reset();
            self.unsent = None;
        }
    }

    /// Draw everything again, for a new texture.
    pub fn repaint(&mut self) {
        self.painter.reset();
    }

    pub fn load_image(&mut self, id: Id) {
        let Some(src) = self.page.dom.attr(id, "src").map(str::to_owned) else {
            return;
        };
        if self.page.dom.tag(id) != "img" || self.sources.get(&id) == Some(&src) {
            return;
        }
        let root = &self.root;
        let image = self
            .files
            .entry(src.clone())
            .or_insert_with(|| {
                let file = src.trim_start_matches("./").trim_start_matches('/');
                Image::decode(&std::fs::read(root.join(file)).ok()?)
            })
            .clone();
        if let Some(i) = &image {
            self.page.media.images.insert(id, (i.width() as f32, i.height() as f32));
        }
        self.sources.insert(id, src);
        self.page.dom.touch(Change::Layout);
    }
    pub fn load_images(&mut self, below: Id) {
        for id in self.page.query(below, "img[src]", true) {
            self.load_image(id);
        }
    }
    pub fn image_handle(&mut self, id: Id) -> f64 {
        let at = self.handles.iter().position(|&h| h == id).unwrap_or_else(|| {
            self.handles.push(id);
            self.handles.len() - 1
        });
        f64::from(IMAGES + at as u32)
    }

    pub fn draw(&mut self, id: u32, ops: &[f64], text: &str) {
        let strings: Vec<&str> = text.split('\u{1}').collect();
        let mut target = self
            .contexts
            .remove(&id)
            .unwrap_or_else(|| (Context::new(300, 150), 0));
        let images = |n: u32| {
            if n >= IMAGES {
                let src = self.sources.get(self.handles.get((n - IMAGES) as usize)?)?;
                self.files.get(src)?.clone()
            } else {
                self.contexts.get(&n).map(|c| c.0.surface.image())
            }
        };
        target.0.run(
            ops,
            &Resources {
                strings: &strings,
                images: &images,
                paths: &self.paths,
            },
        );
        target.1 += 1;
        self.contexts.insert(id, target);
        self.page.dom.touch(Change::Paint);
    }
    pub fn extend_path(&mut self, id: u32, ops: &[f64]) {
        let path = self.paths.entry(id).or_default();
        let mut at = 0;
        while at < ops.len() {
            at += 1 + draw_to(path, Matrix::ONE, ops[at] as u32, &ops[at + 1..]);
        }
    }

    /// Elements whose content box changed since the last call.
    pub fn resized(&mut self) -> Vec<Id> {
        self.page.update();
        let mut out = Vec::new();
        for id in self.page.query(self.page.dom.body, "canvas", true) {
            let size = self.page.client_size(id);
            if self.sizes.insert(id, size) != Some(size) {
                out.push(id);
            }
        }
        out
    }
    pub fn focus_changed(&mut self) {
        let id = self.page.dom.focus;
        self.page.edit.preedit.clear();
        self.page.edit.caret = id.map_or(0, |i| self.page.value(i).chars().count());
        self.page.edit.hidden = false;
    }

    /// The bar of the loading screen: 1.15 s to either side.
    fn travel(&mut self) {
        if !self.page.motion {
            return;
        }
        for id in self.page.query(self.page.dom.body, "#loading:not([hidden]) .loader i", true) {
            let t = (self.opened.elapsed().as_secs_f32() / 1.15) % 2.;
            let t = if t > 1. { 2. - t } else { t };
            let shift = t * t * (3. - 2. * t) * 164.;
            self.page.dom.set_attr(id, "style", &format!("transform:translateX({shift:.2}%)"));
        }
    }
    /// The picture changes by itself: keep asking for patches.
    pub fn animating(&self) -> bool {
        self.page.animating()
            || self.page.motion && !self.page.query(self.page.dom.body, "#loading:not([hidden])", false).is_empty()
    }
    pub fn patch(&mut self) -> Option<Patch> {
        self.travel();
        self.paint();
        let rect = self.unsent.take();
        if rect.is_none() && self.sent == self.painter.glass {
            return None;
        }
        let rect = rect.unwrap_or_default();
        let row = self.surface.width * 4;
        let (from, to) = (rect[0] as usize * 4, rect[2] as usize * 4);
        let mut pixels = Vec::with_capacity((to - from) * (rect[3] - rect[1]) as usize);
        for y in rect[1] as usize..rect[3] as usize {
            pixels.extend_from_slice(&self.surface.pixels()[y * row + from..y * row + to]);
        }
        self.sent = self.painter.glass.clone();
        Some(Patch {
            size: (self.surface.width as u32, self.surface.height as u32),
            rect,
            pixels,
            glass: self.sent.clone(),
        })
    }
    /// Update the bitmap. Returns the part which changed.
    pub fn paint(&mut self) -> Option<[i32; 4]> {
        let dirty = self.repair()?;
        // Hit tests paint as well. Their changes must still reach the screen.
        self.unsent = Some(self.unsent.map_or(dirty, |u| {
            [u[0].min(dirty[0]), u[1].min(dirty[1]), u[2].max(dirty[2]), u[3].max(dirty[3])]
        }));
        Some(dirty)
    }
    fn repair(&mut self) -> Option<[i32; 4]> {
        // Queries from scripts may have brought the page up to date already.
        self.page.update();
        if self.painter.current(&self.page) {
            return None;
        }
        let View { page, scale, surface, painter, contexts, canvas_of, files, sources, .. } = self;
        let pictures = |id: Id| {
            if let Some(n) = canvas_of.get(&id) {
                let (c, version) = contexts.get(n)?;
                return Some((c.surface.image(), *version));
            }
            let image = files.get(sources.get(&id)?)?.clone()?;
            Some((image, 0))
        };
        painter.paint(page, *scale, &pictures, surface)
    }
    pub fn glass(&self) -> &[Glass] {
        &self.painter.glass
    }
    /// The pointer lies over a node. Phase 1 presses it, 2 releases it.
    pub fn point(&mut self, id: Option<Id>, phase: u32) {
        let dom = &mut self.page.dom;
        let held = match phase {
            1 => id,
            2 => None,
            _ => dom.active,
        };
        if (dom.hover, dom.active) != (id, held) {
            // Only rules for controls react, so moving over the scene and
            // between plain boxes costs nothing.
            let control = |dom: &super::dom::Dom, mut at: Option<Id>| {
                while let Some(n) = at {
                    if matches!(dom.tag(n), "button" | "a" | "label" | "input" | "select")
                        || dom.parent(n).is_some_and(|p| dom.attr(p, "id") == Some("native-menu"))
                    {
                        return Some(n);
                    }
                    at = dom.parent(n);
                }
                None
            };
            let before = (control(dom, dom.hover), control(dom, dom.active));
            (dom.hover, dom.active) = (id, held);
            if before != (control(dom, id), control(dom, held)) {
                dom.touch(Change::Style);
            }
        }
    }
    /// Share of the window in which the scene can be seen, by the rules of
    /// scripts/seoul/check-immersion.mjs: the mean transparency, with every
    /// frosted box counted as covered.
    pub fn visible_share(&mut self) -> f64 {
        self.paint();
        let (w, h) = (self.surface.width, self.surface.height);
        let mut alpha: Vec<u8> = self.surface.pixels().iter().skip(3).step_by(4).copied().collect();
        for g in &self.painter.glass {
            let [x, y, gw, gh] = g.rect.map(|v| v.round().max(0.) as usize);
            for row in y.min(h)..(y + gh).min(h) {
                alpha[row * w + x.min(w)..row * w + (x + gw).min(w)].fill(255);
            }
        }
        1. - alpha.iter().map(|&a| f64::from(a)).sum::<f64>() / (w * h) as f64 / 255.
    }
    /// Topmost element at a position in CSS pixels.
    pub fn hit(&mut self, x: f32, y: f32) -> Option<Id> {
        self.paint();
        self.painter.hit(&self.page, x, y)
    }
    /// `hit` on the page as it was painted last.
    pub fn at(&self, x: f32, y: f32) -> Option<Id> {
        self.painter.hit(&self.page, x, y)
    }
    /// Straight alpha, as a file or a test wants it.
    pub fn straight(&self) -> Vec<u8> {
        let mut out = self.surface.pixels().to_vec();
        for p in out.chunks_exact_mut(4) {
            let a = u32::from(p[3]);
            if a > 0 && a < 255 {
                for v in &mut p[..3] {
                    *v = ((u32::from(*v) * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        out
    }
}

fn viewport(width: u32, height: u32, scale: f64, coarse: bool, insets: [f32; 4]) -> Viewport {
    Viewport {
        width: (f64::from(width) / scale) as f32,
        height: (f64::from(height) / scale) as f32,
        coarse,
        insets,
    }
}

/// Rules of index.html. The scene lies behind the page. The list of a select element is drawn
/// here because a browser leaves it to the system.
const OWN: &str = r#"
body{margin:0;color:white}
html,body,#app,#game{background:none!important}
#native-menu{position:fixed;padding:5px;overflow:auto;border-radius:8px;background:#2a2c30f5;border:1px solid #ffffff2b;
box-shadow:0 8px 28px #0009;backdrop-filter:blur(24px);color:#f5f7fa;font:400 13px "Apple SD Gothic Neo",sans-serif;letter-spacing:0}
#native-menu div{height:24px;padding:0 12px 0 24px;border-radius:5px;display:flex;align-items:center;white-space:pre;position:relative}
#native-menu div:hover{background:#2b6ff0;color:#fff}
#native-menu div[aria-selected=true]::before{content:"✓";position:absolute;left:8px}
@media(pointer:coarse){#native-menu{font-size:16px;border-radius:14px}#native-menu div{height:44px;padding:0 14px 0 30px;border-radius:9px}}
"#;
