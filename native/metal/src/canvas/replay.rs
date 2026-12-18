//! Canvas records of a scene bundle (docs/metal-parity/scn-format.md):
//! `["fillRect",0,0,8,8]`, `["=fillStyle","#fff"]` and the numbered
//! gradients, patterns and paths. They become the command stream of
//! context.rs, so both sources share one implementation.
use super::{
    context::{Context, Resources},
    ffi::Matrix,
    surface::{Image, Path, Surface},
};
use serde_json::Value;
use std::collections::HashMap;

/// State which outlives one bundle: later records continue the drawing.
pub struct Replay {
    pub context: Context,
    gradients: HashMap<u64, (Vec<f64>, Vec<(f64, String)>)>,
    patterns: HashMap<u64, Value>,
    paths: HashMap<u32, Path>,
    shadow: [f64; 3],
    tint: String,
    saved: Vec<([f64; 3], String)>,
}

#[derive(Default)]
struct Stream {
    ops: Vec<f64>,
    words: Vec<String>,
}
impl Stream {
    fn put(&mut self, values: &[f64]) {
        self.ops.extend_from_slice(values);
    }
    fn word(&mut self, s: &str) -> f64 {
        self.words.push(s.to_owned());
        (self.words.len() - 1) as f64
    }
}

fn number(v: &Value) -> f64 {
    match v {
        Value::Bool(b) => f64::from(u8::from(*b)),
        // JSON has no infinity. Absent limits are written as null.
        Value::Null => f64::INFINITY,
        v => v.as_f64().unwrap_or(0.),
    }
}
fn numbers(list: &[Value]) -> Vec<f64> {
    list.iter().map(number).collect()
}
fn corners(v: Option<&Value>) -> [f64; 8] {
    let one = |v: &Value| match v {
        Value::Object(p) => [number(&p["x"]), number(&p["y"])],
        v => [number(v); 2],
    };
    let list: Vec<[f64; 2]> = match v {
        Some(Value::Array(a)) => a.iter().map(one).collect(),
        Some(v) => vec![one(v)],
        None => vec![[0.; 2]],
    };
    let at = |i: usize| list.get(i).copied();
    let a = at(0).unwrap_or_default();
    let b = at(1).unwrap_or(a);
    let c = at(2).unwrap_or(a);
    let d = at(3).unwrap_or(b);
    [a[0], a[1], b[0], b[1], c[0], c[1], d[0], d[1]]
}
/// Path commands by name, None for anything else.
fn segment(name: &str, a: &[Value], out: &mut Stream) -> bool {
    let n = numbers(a);
    match name {
        "closePath" => out.put(&[6.]),
        "moveTo" => out.put(&[7., n[0], n[1]]),
        "lineTo" => out.put(&[8., n[0], n[1]]),
        "bezierCurveTo" => {
            out.put(&[9.]);
            out.put(&n[..6]);
        }
        "quadraticCurveTo" => {
            out.put(&[10.]);
            out.put(&n[..4]);
        }
        "arc" => out.put(&[11., n[0], n[1], n[2], n[2], 0., n[3], n[4], n.get(5).copied().unwrap_or(0.)]),
        "ellipse" => {
            out.put(&[11.]);
            out.put(&n[..7]);
            out.put(&[n.get(7).copied().unwrap_or(0.)]);
        }
        "arcTo" => {
            out.put(&[12.]);
            out.put(&n[..5]);
        }
        "rect" => {
            out.put(&[13.]);
            out.put(&n[..4]);
        }
        "roundRect" => {
            out.put(&[14., number(&a[0]), number(&a[1]), number(&a[2]), number(&a[3])]);
            out.put(&corners(a.get(4)));
        }
        _ => return false,
    }
    true
}

/// The commands of a Path2D.
fn shape(list: &Value) -> Result<Path, String> {
    let mut out = Path::default();
    for part in list.as_array().into_iter().flatten() {
        let Some((Value::String(name), a)) = part.as_array().and_then(|o| o.split_first()) else {
            return Err(format!("경로 명령 형식 오류: {part}"));
        };
        match name.as_str() {
            "svg" => out.add(&super::svg::path(a[0].as_str().unwrap_or("")), Matrix::ONE),
            "addPath" => {
                let m = match a.get(1).and_then(Value::as_array).map(|m| numbers(m)).as_deref() {
                    Some(&[a, b, c, d, e, f]) => Matrix::new(a, b, c, d, e, f),
                    _ => Matrix::ONE,
                };
                out.add(&shape(&a[0])?, m);
            }
            _ => {
                let mut s = Stream::default();
                if !segment(name, a, &mut s) {
                    return Err(format!("지원하지 않는 경로 명령 {name}"));
                }
                super::context::draw_to(&mut out, Matrix::ONE, s.ops[0] as u32, &s.ops[1..]);
            }
        }
    }
    Ok(out)
}

/// Pictures a record refers to: other canvases, files and raw pixels.
pub trait Pictures {
    fn image(&self, id: u64) -> Option<Image>;
    fn canvas(&self, id: u64) -> Option<Image>;
    /// Straight RGBA behind an array reference of the bundle.
    fn pixels(&self, data: &Value) -> Option<Vec<u8>>;
}

impl Replay {
    /// `opaque` is `alpha: false` of the web: black at the start.
    pub fn new(width: usize, height: usize, opaque: bool) -> Self {
        let mut context = Context::on(if opaque { Surface::opaque(width, height) } else { Surface::new(width, height) });
        context.surface.smooth_text(true);
        Self {
            context,
            gradients: HashMap::new(),
            patterns: HashMap::new(),
            paths: HashMap::new(),
            shadow: [0.; 3],
            tint: "#0000".into(),
            saved: Vec::new(),
        }
    }

    /// Append the operations of one record. Unknown ones are reported.
    pub fn run(&mut self, ops: &[Value], pictures: &dyn Pictures) -> Result<(), String> {
        let mut s = Stream::default();
        let mut used: Vec<Image> = Vec::new();
        for op in ops {
            let Some((Value::String(name), a)) = op.as_array().and_then(|o| o.split_first()) else {
                return Err(format!("캔버스 명령 형식 오류: {op}"));
            };
            if let Some(property) = name.strip_prefix('=') {
                self.assign(property, &a[0], &mut s, &mut used, pictures)?;
                continue;
            }
            if segment(name, a, &mut s) {
                continue;
            }
            let path = |v: Option<&Value>| v.and_then(|v| v.get("path")).and_then(Value::as_f64);
            let rule = |i: usize| f64::from(u8::from(a.get(i).and_then(Value::as_str) == Some("evenodd")));
            match name.as_str() {
                "save" => {
                    self.saved.push((self.shadow, self.tint.clone()));
                    s.put(&[1.])
                }
                "restore" => {
                    if let Some((shadow, tint)) = self.saved.pop() {
                        (self.shadow, self.tint) = (shadow, tint);
                    }
                    s.put(&[2.])
                }
                "setTransform" | "transform" => {
                    let list = match a.first() {
                        Some(Value::Array(m)) => numbers(m),
                        Some(_) => numbers(a),
                        None => vec![1., 0., 0., 1., 0., 0.],
                    };
                    s.put(&[if name == "transform" { 4. } else { 3. }]);
                    s.put(&list[..6]);
                }
                "resetTransform" => s.put(&[3., 1., 0., 0., 1., 0., 0.]),
                "translate" => s.put(&[4., 1., 0., 0., 1., number(&a[0]), number(&a[1])]),
                "scale" => s.put(&[4., number(&a[0]), 0., 0., number(&a[1]), 0., 0.]),
                "rotate" => {
                    let (sin, cos) = number(&a[0]).sin_cos();
                    s.put(&[4., cos, sin, -sin, cos, 0., 0.]);
                }
                "beginPath" => s.put(&[5.]),
                "fill" => match path(a.first()) {
                    Some(p) => s.put(&[15., rule(1), p]),
                    None => s.put(&[15., rule(0), -1.]),
                },
                "stroke" => s.put(&[16., path(a.first()).unwrap_or(-1.)]),
                "clip" => match path(a.first()) {
                    Some(p) => s.put(&[17., rule(1), p]),
                    None => s.put(&[17., rule(0), -1.]),
                },
                "fillRect" | "strokeRect" | "clearRect" => {
                    let code = match name.as_str() {
                        "fillRect" => 18.,
                        "strokeRect" => 19.,
                        _ => 20.,
                    };
                    s.put(&[code]);
                    s.put(&numbers(&a[..4]));
                }
                "fillText" | "strokeText" => {
                    let text = match &a[0] {
                        Value::String(t) => s.word(t),
                        other => s.word(&other.to_string()),
                    };
                    let limit = a.get(3).map_or(f64::INFINITY, number);
                    s.put(&[if name == "fillText" { 21. } else { 22. }, text, number(&a[1]), number(&a[2]), limit]);
                }
                "setLineDash" => {
                    let mut list = numbers(a[0].as_array().map_or(&[][..], |v| v));
                    if list.len() % 2 == 1 {
                        list.extend(list.clone());
                    }
                    s.put(&[32., list.len() as f64]);
                    s.put(&list);
                }
                "drawImage" => {
                    if let Some(image) = picture(&a[0], pictures) {
                        let n = numbers(&a[1..]);
                        let (w, h) = (image.width() as f64, image.height() as f64);
                        let to = match n[..] {
                            [x, y] => [0., 0., w, h, x, y, w, h],
                            [x, y, u, v] => [0., 0., w, h, x, y, u, v],
                            _ => n[..8].try_into().map_err(|_| "drawImage 인자 수 오류")?,
                        };
                        used.push(image);
                        s.put(&[23., (used.len() - 1) as f64]);
                        s.put(&to);
                    }
                }
                "putImageData" => {
                    // Pixels bypass the transform, so finish the drawing first.
                    self.flush(&mut s, &mut used);
                    let p = &a[0]["pixels"];
                    if let Some(data) = pictures.pixels(&p["data"]) {
                        self.context.write(&data, number(&a[1]) as i32, number(&a[2]) as i32, number(&p["width"]) as usize);
                    }
                }
                "#gradient" => {
                    let n = numbers(&a[2..]);
                    let ends = match a[1].as_str() {
                        Some("linear") => vec![n[0], n[1], -1., n[2], n[3], -1.],
                        Some("radial") => n[..6].to_vec(),
                        other => return Err(format!("지원하지 않는 그라디언트 {other:?}")),
                    };
                    self.gradients.insert(number(&a[0]) as u64, (ends, Vec::new()));
                }
                "#stop" => {
                    if let Some(g) = self.gradients.get_mut(&(number(&a[0]) as u64)) {
                        g.1.push((number(&a[1]), a[2].as_str().unwrap_or("").to_owned()));
                    }
                }
                "#pattern" => {
                    self.patterns.insert(number(&a[0]) as u64, a[1].clone());
                }
                "#path" => {
                    let shape = shape(&a[1])?;
                    self.paths.insert(number(&a[0]) as u32, shape);
                }
                "#matrix" => (),
                other => return Err(format!("지원하지 않는 캔버스 명령 {other}")),
            }
        }
        self.flush(&mut s, &mut used);
        Ok(())
    }

    fn assign(&mut self, name: &str, v: &Value, s: &mut Stream, used: &mut Vec<Image>, pictures: &dyn Pictures) -> Result<(), String> {
        let text = v.as_str().unwrap_or("");
        let code = |list: &[(&str, f64)]| list.iter().find(|c| c.0 == text).map_or(0., |c| c.1);
        match name {
            "fillStyle" | "strokeStyle" => {
                let kind = if name == "fillStyle" { 0. } else { 1. };
                if let Some(id) = v.get("gradient").and_then(Value::as_u64) {
                    let Some((ends, stops)) = self.gradients.get(&id) else {
                        return Err(format!("그라디언트 {id} 없음"));
                    };
                    let n = stops.len() as f64;
                    let stops: Vec<f64> = stops.iter().flat_map(|(p, c)| [*p, s.word(c)]).collect();
                    s.put(&[26., kind]);
                    s.put(ends);
                    s.put(&[n]);
                    s.put(&stops);
                } else if let Some(id) = v.get("pattern").and_then(Value::as_u64) {
                    if let Some(image) = self.patterns.get(&id).and_then(|p| picture(p, pictures)) {
                        used.push(image);
                        s.put(&[27., kind, (used.len() - 1) as f64]);
                    }
                } else {
                    let w = s.word(text);
                    s.put(&[24. + kind, w]);
                }
            }
            "lineWidth" => s.put(&[28., number(v)]),
            "lineCap" => s.put(&[29., code(&[("round", 1.), ("square", 2.)])]),
            "lineJoin" => s.put(&[30., code(&[("round", 1.), ("bevel", 2.)])]),
            "miterLimit" => s.put(&[31., number(v)]),
            "lineDashOffset" => s.put(&[33., number(v)]),
            "font" => {
                let w = s.word(text);
                s.put(&[34., w, 0.]);
            }
            "textAlign" => s.put(&[35., code(&[("center", 1.), ("right", 2.), ("end", 2.)])]),
            "textBaseline" => s.put(&[36., code(&[("middle", 1.), ("top", 2.), ("bottom", 3.), ("hanging", 4.), ("ideographic", 5.)])]),
            "globalAlpha" => s.put(&[37., number(v)]),
            "globalCompositeOperation" => {
                let w = s.word(text);
                s.put(&[38., w]);
            }
            "shadowColor" | "shadowBlur" | "shadowOffsetX" | "shadowOffsetY" => {
                match name {
                    "shadowColor" => self.tint = text.to_owned(),
                    "shadowOffsetX" => self.shadow[0] = number(v),
                    "shadowOffsetY" => self.shadow[1] = number(v),
                    _ => self.shadow[2] = number(v),
                }
                let w = s.word(&self.tint);
                s.put(&[39., self.shadow[0], self.shadow[1], self.shadow[2], w]);
            }
            "imageSmoothingEnabled" => s.put(&[40., number(v)]),
            "imageSmoothingQuality" | "direction" | "fontKerning" => (),
            "letterSpacing" if text == "0px" => (),
            "filter" if text == "none" => (),
            _ => return Err(format!("지원하지 않는 캔버스 속성 {name}={v}")),
        }
        Ok(())
    }

    fn flush(&mut self, s: &mut Stream, used: &mut Vec<Image>) {
        let strings: Vec<&str> = s.words.iter().map(String::as_str).collect();
        self.context.run(
            &s.ops,
            &Resources {
                strings: &strings,
                images: &|i| used.get(i as usize).cloned(),
                paths: &self.paths,
            },
        );
        *s = Stream::default();
        used.clear();
    }
}

fn picture(v: &Value, pictures: &dyn Pictures) -> Option<Image> {
    if let Some(id) = v.get("canvas").and_then(Value::as_u64) {
        return pictures.canvas(id);
    }
    pictures.image(v.get("image")?.as_u64()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct Nothing;
    impl Pictures for Nothing {
        fn image(&self, _: u64) -> Option<Image> {
            None
        }
        fn canvas(&self, _: u64) -> Option<Image> {
            let mut c = Context::new(2, 2);
            c.write(&[255, 0, 0, 255].repeat(4), 0, 0, 2);
            Some(c.surface.image())
        }
        fn pixels(&self, _: &Value) -> Option<Vec<u8>> {
            Some([0, 0, 255, 255].repeat(4))
        }
    }

    #[test]
    fn records_draw_like_the_calls_they_came_from() {
        let mut r = Replay::new(40, 20, false);
        let ops = json!([
            ["=fillStyle", "#0f0"], ["fillRect", 0, 0, 40, 20],
            ["#gradient", 1, "linear", 0, 0, 10, 0], ["#stop", 1, 0, "#000"], ["#stop", 1, 1, "#fff"],
            ["save"], ["=fillStyle", {"gradient": 1}], ["translate", 20, 0], ["fillRect", 0, 0, 10, 10], ["restore"],
            ["fillRect", 0, 10, 5, 5],
            ["drawImage", {"canvas": 3}, 10, 0, 4, 4],
            ["putImageData", {"pixels": {"width": 2, "height": 2, "data": null}}, 0, 0],
            ["#path", 9, [["moveTo", 30, 10], ["lineTo", 40, 10], ["lineTo", 40, 20], ["lineTo", 30, 20], ["closePath"]]],
            ["=fillStyle", "white"], ["fill", {"path": 9}],
            ["#path", 10, [["svg", "M0 16H4V20H0Z"], ["addPath", [["svg", "M0 0h4v4h-4z"]], [1, 0, 0, 1, 6, 16]]]],
            ["=fillStyle", "#00f"], ["fill", {"path": 10}],
        ]);
        r.run(ops.as_array().unwrap(), &Nothing).unwrap();
        let at = |x, y| <[u8; 4]>::try_from(r.context.read(x, y, 1, 1)).unwrap();
        assert_eq!(at(0, 0), [0, 0, 255, 255]);
        assert_eq!(at(11, 1), [255, 0, 0, 255]);
        assert_eq!(at(3, 12), [0, 255, 0, 255]);
        assert_eq!(at(35, 15), [255; 4]);
        assert_eq!([at(1, 18), at(5, 18), at(8, 18)], [[0, 0, 255, 255], [0, 255, 0, 255], [0, 0, 255, 255]]);
        let mid = at(25, 5);
        assert!(mid[0] == mid[1] && (125..=145).contains(&mid[0]), "{mid:?}");
        assert!(r.run(&[json!(["=filter", "blur(2px)"])], &Nothing).is_err());
    }

    #[test]
    fn an_opaque_canvas_is_black_where_nothing_was_drawn() {
        let mut r = Replay::new(8, 4, true);
        let ops = json!([["=fillStyle", "#f00"], ["fillRect", 0, 0, 4, 4], ["=globalAlpha", 0.5], ["clearRect", 0, 0, 2, 4]]);
        r.run(ops.as_array().unwrap(), &Nothing).unwrap();
        let at = |x| <[u8; 4]>::try_from(r.context.read(x, 1, 1, 1)).unwrap();
        assert_eq!([at(0), at(3), at(6)], [[0, 0, 0, 255], [255, 0, 0, 255], [0, 0, 0, 255]]);
    }
}
