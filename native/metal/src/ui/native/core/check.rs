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
    pub built: Duration,
    pub drawn: Duration,
}
#[derive(Default)]
pub struct Report {
    pub wrong: usize,
    pub worst: f32,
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
                let face = font::primary(&item.style.spec());
                let text: String = item.chars[f.range.clone()].iter().collect();
                let [x, y, w, h] = hull(n.matrix, [cx + f.x, cy + line.baseline - face.ascent, f.width, face.ascent + face.descent]);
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
fn differences(web: &Value, own: &[Text]) -> Vec<String> {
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
                if (o[0] - b[0]).abs() > 0.06 || (o[1] - b[1]).abs() > 0.06 {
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

/// Every state in folders named by window size. `name`_STATES narrows them,
/// `name`_OUTPUT receives web, application and four times their difference.
pub fn run(root: &Path, name: &str, show: impl Fn(&Path) -> Shown) -> Report {
    let only = std::env::var(format!("{name}_STATES")).unwrap_or_default();
    let only: Vec<&str> = only.split(',').filter(|s| !s.is_empty()).collect();
    let output = std::env::var_os(format!("{name}_OUTPUT"));
    let mut folders: Vec<_> = std::fs::read_dir(root).unwrap().map(|f| f.unwrap().path()).filter(|p| p.is_dir()).collect();
    folders.sort();
    let mut report = Report::default();
    let mut parts = Vec::new();
    let mut spent = [Duration::ZERO; 2];
    for folder in folders {
        let size = folder.file_name().unwrap().to_string_lossy().into_owned();
        let mut files: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|f| f.unwrap().path()).collect();
        files.retain(|f| f.extension().is_some_and(|e| e == "json"));
        files.sort();
        for file in files {
            let state = file.file_stem().unwrap().to_string_lossy().into_owned();
            if !only.is_empty() && !only.iter().any(|o| state == *o || size == *o || format!("{size}/{state}") == *o) {
                continue;
            }
            let shown = show(&file);
            spent[0] += shown.built;
            spent[1] += shown.drawn;
            let (w, h, web) = picture(&file.with_extension("png"));
            let own = shown.surface.pixels();
            assert_eq!(own.len(), web.len(), "{size} {state}");
            let pairs: Vec<_> = web.chunks_exact(4).zip(own.chunks_exact(4)).map(|(a, b)| (over(a, true), over(b, false))).collect();
            let gap = |p: &([f32; 3], [f32; 3])| (0..3).map(|i| (p.0[i] - p.1[i]).abs()).fold(0., f32::max);
            let part = pairs.iter().filter(|p| gap(p) > 48.).count() as f32 / pairs.len() as f32 * 100.;
            if let Some(out) = &output {
                let mut rgb = Vec::with_capacity(w * h * 9);
                for row in pairs.chunks_exact(w) {
                    rgb.extend(row.iter().flat_map(|p| p.0.map(|v| v as u8)));
                    rgb.extend(row.iter().flat_map(|p| p.1.map(|v| v as u8)));
                    rgb.extend(row.iter().flat_map(|p| [0, 1, 2].map(|i| ((p.0[i] - p.1[i]).abs() * 4.).min(255.) as u8)));
                }
                save(&Path::new(out).join(&size).join(format!("{state}.png")), w * 3, h, &rgb);
            }
            let list = differences(&shown.boxes, &shown.texts);
            if !list.is_empty() {
                report.wrong += 1;
                println!("{size} {state}: 글자 차이 {}, 크게 다른 화소 {part:.3}%", list.len());
                list.iter().take(8).for_each(|d| println!("    {d}"));
            }
            report.worst = report.worst.max(part);
            parts.push((part, format!("{size} {state}")));
        }
    }
    assert!(!parts.is_empty(), "비교한 화면이 없음");
    parts.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mean = |d: Duration| d.as_secs_f64() * 1000. / parts.len().max(1) as f64;
    println!("{}개 화면, 글자 위치가 다른 화면 {}개", parts.len(), report.wrong);
    println!("평균 배치 {:.2} ms, 처음 그리기 {:.2} ms", mean(spent[0]), mean(spent[1]));
    parts.iter().take(12).for_each(|(p, n)| println!("  크게 다른 화소 {p:.3}% {n}"));
    report
}
