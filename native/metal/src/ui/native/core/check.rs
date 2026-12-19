//! Comparison of a native screen with its Chromium reference, for tests.
use super::{
    layout::{Content, Tree, hull},
    style::Overflow,
};
use crate::canvas::{font, surface::Surface};
use serde_json::Value;
use std::{path::Path, time::Duration};

type Area = [f32; 4];
/// Text without spaces, and the box of its first font.
pub type Text = (String, Area);
pub struct Shown {
    pub texts: Vec<Text>,
    pub boxes: Value,
    pub surface: Surface,
    /// Width in points.
    pub width: f32,
    /// More than one pixel per point, but rounded to whole points by the
    /// browser, as on a phone.
    pub fine: bool,
    pub built: Duration,
    pub drawn: Duration,
}
pub struct Report {
    pub wrong: usize,
    pub worst: f32,
}

/// Milliseconds this thread has computed, whatever else the machine does.
pub fn spent() -> f64 {
    unsafe extern "C" {
        fn clock_gettime_nsec_np(clock: i32) -> u64;
    }
    const CLOCK_THREAD_CPUTIME_ID: i32 = 16;
    unsafe { clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID) as f64 / 1e6 }
}
pub fn surface(width: f32, height: f32, scale: f32) -> Surface {
    Surface::new((width * scale).round() as usize, (height * scale).round() as usize)
}
fn bare(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}
/// Whether a box is inside of a list, also in part.
fn inside(a: &Area, list: &Area) -> bool {
    a[1] + a[3] > list[1] + 1. && a[1] < list[1] + list[3] - 1.
}
/// One entry per style and line, in document order. Rows which are scrolled
/// out of their list do not count.
pub fn texts<A>(tree: &Tree<A>) -> Vec<Text> {
    let mut out = Vec::new();
    for (i, n) in tree.nodes.iter().enumerate() {
        let Content::Text(items) = &n.content else { continue };
        let mut lists = Vec::new();
        let mut moved = [0.; 2];
        let mut at = i;
        while at != 0 {
            at = tree.nodes[at].parent;
            let n = tree.nodes[at].nudge;
            moved = [moved[0] + n[0], moved[1] + n[1]];
            if tree.nodes[at].style.overflow == Overflow::Scroll {
                lists.push(tree.nodes[at].area());
            }
        }
        let [cx, cy, ..] = n.content_area();
        for line in &n.lines {
            for f in &line.fragments {
                let item = &items[f.item];
                let [ascent, descent, _] = font::primary(&item.style.spec()).enlarged(tree.grid).map(|v| v / tree.grid);
                let text: String = item.chars[f.range.clone()].iter().collect();
                let [x, y, w, h] = hull(n.matrix, [cx + f.x, cy + line.baseline - ascent, f.width, ascent + descent]);
                if lists.iter().all(|l| inside(&[x, y, w, h], l)) {
                    // The web reports places before they are rounded.
                    out.push((bare(&text), [x - moved[0], y - moved[1], w, h]));
                }
            }
        }
    }
    out
}
/// One entry per text node and line.
fn wanted(v: &Value) -> Vec<Text> {
    let area = |v: &Value| -> Area { std::array::from_fn(|i| v[i].as_f64().unwrap_or(0.) as f32) };
    let mut hidden = None;
    let mut lists: Vec<(u64, Area)> = Vec::new();
    let mut out = Vec::new();
    for e in v.as_array().into_iter().flatten() {
        let (d, name) = (e["d"].as_u64().unwrap(), e["n"].as_str().unwrap());
        if hidden.is_some_and(|h| d <= h) {
            hidden = None;
        }
        if name.contains("#toast") || name.contains("#capture-credit") || name.contains("#install-help") {
            hidden = Some(d);
        }
        while lists.last().is_some_and(|l| d <= l.0) {
            lists.pop();
        }
        let scrolls = [".s-results", ".call-list", "aside", "dialog#sheet", ".menu-board", ".route-board"];
        if scrolls.iter().any(|s| name.contains(s)) {
            lists.push((d, area(&e["b"])));
        }
        if hidden.is_none() && name.starts_with('"') {
            let text = bare(name.trim_matches('"'));
            let lines = e["l"].as_array().unwrap();
            for (i, line) in lines.iter().enumerate() {
                // The dots of a cut text have a box of their own.
                if i > 0 && lines[i - 1][1] == line[1] {
                    continue;
                }
                if !lists.iter().all(|l| inside(&area(line), &l.1)) {
                    continue;
                }
                // Only the first line can be named: the text is cut off.
                out.push((if i == 0 { text.clone() } else { String::new() }, area(line)));
            }
        }
    }
    out
}
fn differences(web: &Value, own: &[Text], limit: f32) -> Vec<String> {
    let mut own = own.to_vec();
    own.retain(|o| !o.0.is_empty());
    let far = |a: &Area, b: &Area| (a[0] - b[0]).abs() + (a[1] - b[1]).abs();
    let mut out = Vec::new();
    for (text, b) in wanted(web) {
        let same = |o: &Text| text.is_empty() || o.0 == text || o.0.starts_with(&text) || text.starts_with(&o.0);
        let near = own.iter().enumerate().filter(|(_, o)| same(o)).min_by(|p, q| far(&p.1.1, &b).total_cmp(&far(&q.1.1, &b)));
        match near.map(|(i, _)| i) {
            Some(i) => {
                let (name, o) = own.remove(i);
                // Widths of cut texts differ: there the box is measured.
                if (o[0] - b[0]).abs() > limit || (o[1] - b[1]).abs() > limit {
                    out.push(format!("{name}: 웹 {b:?} 앱 {o:?}"));
                }
            }
            None => out.push(format!("{text}: 앱에 없음 {b:?}")),
        }
    }
    out.extend(own.into_iter().map(|(t, b)| format!("{t}: 웹에 없음 {b:?}")));
    out
}

pub fn picture(path: &Path) -> (usize, usize, Vec<u8>) {
    let file = std::io::BufReader::new(std::fs::File::open(path).unwrap());
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut data).unwrap();
    let data = match info.color_type {
        png::ColorType::Rgba => data,
        png::ColorType::Rgb => data.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        other => panic!("{other:?}"),
    };
    (info.width as usize, info.height as usize, data)
}
/// Both over a mid tone, as a scene is.
fn over(p: &[u8], straight: bool) -> [f32; 3] {
    const SCENE: [f32; 3] = [96., 112., 128.];
    let a = f32::from(p[3]) / 255.;
    std::array::from_fn(|i| f32::from(p[i]) * if straight { a } else { 1. } + SCENE[i] * (1. - a))
}
fn save(path: &Path, w: usize, h: usize, rgb: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut png = png::Encoder::new(file, w as u32, h as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header().unwrap().write_image_data(rgb).unwrap();
}

/// One compared state.
struct Judged {
    name: String,
    part: f32,
    differences: Vec<String>,
    spent: [Duration; 2],
}
/// Every state in folders named by window size. `name`_STATES narrows them,
/// `name`_OUTPUT receives web, application and four times their difference.
pub fn run(root: &Path, name: &str, show: impl Fn(&Path) -> Shown + Sync) -> Report {
    let only = std::env::var(format!("{name}_STATES")).unwrap_or_default();
    let only: Vec<&str> = only.split(',').filter(|s| !s.is_empty()).collect();
    let output = std::env::var_os(format!("{name}_OUTPUT"));
    let mut files = Vec::new();
    for folder in std::fs::read_dir(root).unwrap().map(|f| f.unwrap().path()).filter(|p| p.is_dir()) {
        let size = folder.file_name().unwrap().to_string_lossy().into_owned();
        for file in std::fs::read_dir(&folder).unwrap().map(|f| f.unwrap().path()) {
            let state = file.file_stem().unwrap().to_string_lossy().into_owned();
            let wanted = only.is_empty() || only.iter().any(|o| state == *o || size == *o || format!("{size}/{state}") == *o);
            if wanted && file.extension().is_some_and(|e| e == "json") {
                files.push((size.clone(), state, file));
            }
        }
    }
    files.sort();
    assert!(!files.is_empty(), "비교한 화면이 없음");
    let judge = |(size, state, file): &(String, String, std::path::PathBuf)| {
        let shown = show(file);
        let (w, h, web) = picture(&file.with_extension("png"));
        let own = shown.surface.pixels();
        assert_eq!(own.len(), web.len(), "{size} {state}");
        let pairs: Vec<_> = web.chunks_exact(4).zip(own.chunks_exact(4)).map(|(a, b)| (over(a, true), over(b, false))).collect();
        let gap = |p: &([f32; 3], [f32; 3])| (0..3).map(|i| (p.0[i] - p.1[i]).abs()).fold(0., f32::max);
        // There the browser may round a line or a list to the other pixel.
        // Such a place has its colour beside it.
        let reach = if shown.fine { 1i32 } else { 0 };
        let found = |i: usize| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let near = (-reach..=reach).flat_map(|v| (-reach..=reach).map(move |u| (x + u, y + v)));
            let inside = near.filter(|&(x, y)| x >= 0 && y >= 0 && x < w as i32 && y < h as i32);
            inside.map(|(x, y)| y as usize * w + x as usize).any(|k| gap(&(pairs[i].0, pairs[k].1)) <= 48.)
        };
        let far = pairs.iter().enumerate().filter(|(i, p)| gap(p) > 48. && !found(*i)).count();
        let part = far as f32 / pairs.len() as f32 * 100.;
        if let Some(out) = &output {
            let mut rgb = Vec::with_capacity(w * h * 9);
            for row in pairs.chunks_exact(w) {
                rgb.extend(row.iter().flat_map(|p| p.0.map(|v| v as u8)));
                rgb.extend(row.iter().flat_map(|p| p.1.map(|v| v as u8)));
                rgb.extend(row.iter().flat_map(|p| [0, 1, 2].map(|i| ((p.0[i] - p.1[i]).abs() * 4.).min(255.) as u8)));
            }
            save(&Path::new(out).join(size).join(format!("{state}.png")), w * 3, h, &rgb);
        }
        // With real device pixels an arrow of the Korean font is 0.07 pt wider
        // in Chromium, and what is aligned to the right moves by that.
        let limit = if shown.surface.width as f32 > shown.width * 1.5 && !shown.fine { 0.08 } else { 0.06 };
        let differences = differences(&shown.boxes, &shown.texts, limit);
        Judged { name: format!("{size} {state}"), part, differences, spent: [shown.built, shown.drawn] }
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut out = Vec::new();
        while let Some(file) = files.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            out.push(judge(file));
        }
        out
    };
    let mut all: Vec<Judged> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    all.sort_by(|a, b| a.name.cmp(&b.name));
    for j in all.iter().filter(|j| !j.differences.is_empty()) {
        println!("{}: 글자 차이 {}, 크게 다른 화소 {:.3}%", j.name, j.differences.len(), j.part);
        j.differences.iter().take(8).for_each(|d| println!("    {d}"));
    }
    let wrong = all.iter().filter(|j| !j.differences.is_empty()).count();
    let mean = |i: usize| all.iter().map(|j| j.spent[i].as_secs_f64()).sum::<f64>() * 1000. / all.len() as f64;
    println!("{}개 화면, 글자 위치가 다른 화면 {wrong}개", all.len());
    println!("평균 배치 {:.2} ms, 처음 그리기 {:.2} ms", mean(0), mean(1));
    all.sort_by(|a, b| b.part.total_cmp(&a.part));
    all.iter().take(12).for_each(|j| println!("  크게 다른 화소 {:.3}% {}", j.part, j.name));
    Report { wrong, worst: all[0].part }
}
