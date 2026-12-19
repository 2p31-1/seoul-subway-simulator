//! Draw the canvas records of Chrome scene bundles with the app's own canvas
//! and compare them with the pixels Chrome stored in the same records.
//!
//!     canvas-replay <bundle.scn>... [--out folder] [--all | --id n]
//!
//! Bundles of one scene are applied in order. Pictures (Chrome | app |
//! difference) are written for the canvases that differ most. Text widths which
//! Chrome measured for the same drawings are compared as well.
//!
//! The ported code draws with `Pen` instead. With `--features trace` the same
//! operations go through a pen too, and its pixels must be equal.
use seoul_canvas::{
    context::measure,
    replay::{Pictures, Replay},
    surface::Image,
};
use serde_json::Value;
use std::{collections::BTreeMap, path::PathBuf, time::Instant};

struct Bundle {
    json: Value,
    data: Vec<u8>,
    start: usize,
}
impl Bundle {
    fn read(path: &str) -> Result<Self, String> {
        let data = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        if !data.starts_with(b"SCN1") || data.len() < 16 {
            return Err(format!("{path}: SCN1 묶음이 아님"));
        }
        let n = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let json = serde_json::from_slice(data.get(16..16 + n).ok_or("짧은 묶음")?).map_err(|e| e.to_string())?;
        Ok(Self { json, data, start: (16 + n).next_multiple_of(16) })
    }
    fn bytes(&self, r: &Value) -> Option<&[u8]> {
        let at = self.start + r["at"].as_u64()? as usize;
        self.data.get(at..at + r["bytes"].as_u64()? as usize)
    }
}

/// Chrome's `measureText` against ours: the largest difference of each metric.
#[derive(Default)]
struct Rulers {
    count: usize,
    missing: usize,
    worst: [(f64, String); 7],
    /// Texts whose width is more than 0.05 px off.
    wide: Vec<(f64, String)>,
}
impl Rulers {
    fn check(&mut self, json: &Value) {
        for r in json["rulers"].as_array().into_iter().flatten() {
            let word = |i: usize| r[i].as_str().unwrap_or("");
            let align = match word(2) {
                "center" => 1,
                "right" | "end" => 2,
                _ => 0,
            };
            let baseline = match word(3) {
                "middle" => 1,
                "top" => 2,
                "bottom" => 3,
                "hanging" => 4,
                "ideographic" => 5,
                _ => 0,
            };
            self.count += 1;
            let Some(app) = measure(word(0), word(1), align, baseline, r[4].as_f64().unwrap_or(0.)) else {
                self.missing += 1;
                continue;
            };
            for (k, app) in app.into_iter().enumerate() {
                let web = r[5][k].as_f64().unwrap_or(0.);
                let d = (app - web).abs();
                let name = || format!("{} \"{}\" Chrome {web} 앱 {app}", word(0), word(1));
                if k == 0 && d > 0.05 {
                    self.wide.push((d, name()));
                }
                if d > self.worst[k].0 {
                    self.worst[k] = (d, name());
                }
            }
        }
    }
    fn report(mut self) {
        if self.count == 0 {
            return;
        }
        println!("글자 폭 {}개, 재지 못함 {}, 폭이 0.05 px 넘게 다름 {}", self.count, self.missing, self.wide.len());
        for (name, (d, text)) in ["폭", "왼쪽", "오른쪽", "위", "아래", "글꼴 위", "글꼴 아래"].iter().zip(&self.worst) {
            println!("  {name} 최대 차이 {d:.4}  {text}");
        }
        self.wide.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (d, text) in self.wide.iter().take(12) {
            println!("  {d:.3}  {text}");
        }
    }
}

struct Shelf<'a> {
    bundle: &'a Bundle,
    canvases: &'a BTreeMap<u64, Replay>,
    files: &'a BTreeMap<u64, PathBuf>,
}
impl Pictures for Shelf<'_> {
    fn image(&self, id: u64) -> Option<Image> {
        Image::decode(&std::fs::read(self.files.get(&id)?).ok()?)
    }
    fn canvas(&self, id: u64) -> Option<Image> {
        Some(self.canvases.get(&id)?.context.surface.image())
    }
    fn pixels(&self, data: &Value) -> Option<Vec<u8>> {
        self.bundle.bytes(data).map(<[u8]>::to_vec)
    }
}

/// The operations drawn by a pen, with the pictures the replay has drawn.
#[cfg(feature = "trace")]
fn by_pen(size: (usize, usize), opaque: bool, ops: &Value, shelf: &Shelf) -> Vec<u8> {
    use seoul_canvas::{pen::Pen, trace};
    struct Same<'a>(&'a Shelf<'a>);
    impl trace::Pictures for Same<'_> {
        fn image(&self, id: u64) -> Image {
            self.0.image(id).expect("image")
        }
        fn canvas(&self, id: u64) -> Image {
            self.0.canvas(id).expect("canvas")
        }
        fn pixels(&self, data: &Value) -> Vec<u8> {
            self.0.pixels(data).expect("pixels")
        }
    }
    let (w, h) = (size.0 as f64, size.1 as f64);
    let pen = if opaque { Pen::opaque(w, h) } else { Pen::new(w, h) };
    trace::replay(&pen, ops, &Same(shelf));
    pen.finish().pixels
}

struct Row {
    name: String,
    /// Share of pixels, in percent, which differ by more than 16 and 64 levels.
    some: f64,
    big: f64,
    mean: f64,
    text: String,
    picture: Option<(u32, u32, Vec<u8>)>,
}

fn main() -> Result<(), String> {
    let (mut files, mut out, mut all, mut only) = (Vec::new(), None, false, None);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" => out = Some(PathBuf::from(args.next().ok_or("--out 폴더")?)),
            "--all" => all = true,
            "--id" => only = Some(args.next().and_then(|v| v.parse::<u64>().ok()).ok_or("--id 번호")?),
            _ => files.push(a),
        }
    }
    if files.is_empty() {
        return Err("canvas-replay <묶음.scn>... [--out 폴더] [--all | --id 번호]".into());
    }
    let shared = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../public");
    let (mut canvases, mut pictures) = (BTreeMap::<u64, Replay>::new(), BTreeMap::new());
    let (mut rows, mut failed) = (Vec::<Row>::new(), 0);
    let mut rulers = Rulers::default();
    #[cfg(feature = "trace")]
    let (mut pens, mut unequal) = (0, 0);
    for (step, file) in files.iter().enumerate() {
        let bundle = Bundle::read(file)?;
        rulers.check(&bundle.json);
        // Texture names say what a canvas is for.
        let mut uses = BTreeMap::<u64, String>::new();
        for t in bundle.json["texture"].as_array().into_iter().flatten() {
            if let (Some(i), Some(n)) = (t["image"].as_u64(), t["name"].as_str()) {
                uses.insert(i, n.to_owned());
            }
        }
        for image in bundle.json["image"].as_array().into_iter().flatten() {
            let id = image["id"].as_u64().unwrap_or(0);
            match image["kind"].as_str() {
                Some("file") => {
                    pictures.insert(id, shared.join(image["path"].as_str().unwrap_or("")));
                    continue;
                }
                Some("canvas") => (),
                _ => continue,
            }
            let (w, h) = (image["width"].as_u64().unwrap_or(0) as usize, image["height"].as_u64().unwrap_or(0) as usize);
            if w * h == 0 {
                continue;
            }
            let ops = image["ops"].as_array().map_or(&[][..], |v| v);
            let mut replay = match canvases.remove(&id) {
                Some(r) if image["reset"] != true => r,
                _ => Replay::new(w, h, image["opaque"] == true),
            };
            let start = Instant::now();
            let shelf = Shelf { bundle: &bundle, canvases: &canvases, files: &pictures };
            let result = replay.run(ops, &shelf);
            let ms = start.elapsed().as_secs_f64() * 1e3;
            let app = replay.context.read(0, 0, w, h);
            #[cfg(feature = "trace")]
            if image["reset"] == true {
                let pen = by_pen((w, h), image["opaque"] == true, &image["ops"], &shelf);
                let worst = pen.iter().zip(&app).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
                pens += 1;
                if worst > 0 {
                    let n = pen.chunks(4).zip(app.chunks(4)).filter(|(a, b)| a != b).count();
                    unequal += 1;
                    println!("펜과 다름 {step}-{id} {w}x{h}: 화소 {n}개, 최대 {worst}");
                }
            }
            canvases.insert(id, replay);
            let name = format!("{step}-{id}");
            if let Err(e) = result {
                failed += 1;
                println!("실패 {name} {w}x{h}: {e}");
            }
            if let Some(to) = std::env::var_os("CANVAS_RAW") {
                std::fs::write(PathBuf::from(to).join(format!("{name}.rgba")), &app).map_err(|e| e.to_string())?;
            }
            let Some(web) = bundle.bytes(&image["pixels"]) else { continue };
            let (mut some, mut big, mut sum) = (0, 0, 0.);
            let mut heat = vec![0u8; w * h];
            let over = |p: &[u8], c: usize| i32::from(p[c]) * i32::from(p[3]) / 255;
            for (i, (a, b)) in web.chunks_exact(4).zip(app.chunks_exact(4)).enumerate() {
                let d = (0..3).map(|c| (over(a, c) - over(b, c)).abs()).max().unwrap().max((i32::from(a[3]) - i32::from(b[3])).abs());
                some += usize::from(d > 16);
                big += usize::from(d > 64);
                sum += f64::from(d);
                heat[i] = (d * 4).min(255) as u8;
            }
            let n = (w * h) as f64;
            let (some, big, mean) = (some as f64 / n * 100., big as f64 / n * 100., sum / n);
            let wanted = only == Some(id) || only.is_none() && (all || some > 0.5);
            let picture = (out.is_some() && wanted).then(|| {
                let tall = w > h * 2;
                let (cols, lines) = if tall { (1, 3) } else { (3, 1) };
                let mut sheet = vec![255u8; w * cols * h * lines * 3];
                for k in 0..3 {
                    let (ox, oy) = if tall { (0, k * h) } else { (k * w, 0) };
                    for i in 0..w * h {
                        let at = ((oy + i / w) * w * cols + ox + i % w) * 3;
                        for c in 0..3 {
                            sheet[at + c] = match k {
                                0 => over(&web[4 * i..], c) as u8,
                                1 => over(&app[4 * i..], c) as u8,
                                _ => heat[i],
                            };
                        }
                    }
                }
                ((w * cols) as u32, (h * lines) as u32, sheet)
            });
            rows.push(Row {
                text: format!("{w}x{h} 명령 {} {ms:.0} ms {}", ops.len(), uses.get(&id).map_or("", |s| s)),
                name, some, big, mean, picture,
            });
        }
    }
    rows.sort_by(|a, b| b.some.total_cmp(&a.some));
    if let Some(out) = &out {
        std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    }
    for r in &rows {
        println!("{:10} >16 {:6.2}%  >64 {:6.2}%  평균 {:6.3}  {}", r.name, r.some, r.big, r.mean, r.text);
        if let (Some(out), Some((w, h, sheet))) = (&out, &r.picture) {
            image::save_buffer(out.join(format!("{}.png", r.name)), sheet, *w, *h, image::ColorType::Rgb8).map_err(|e| e.to_string())?;
        }
    }
    rulers.report();
    println!("캔버스 {}개, 실패 {failed}", rows.len());
    #[cfg(feature = "trace")]
    println!("펜으로도 그린 캔버스 {pens}개, 다른 것 {unequal}개");
    if failed > 0 { Err(format!("실행하지 못한 캔버스 {failed}개")) } else { Ok(()) }
}
