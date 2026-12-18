//! The page as seen from JavaScript: `native.dom` and `native.canvasKit`
//! for js/ui/dom.js and js/canvas/context.js.
use super::{
    css,
    dom::Change,
    view::{View, with},
};
use crate::canvas::context;
use crate::host::jsc::{self, Engine, Ref};


struct Args {
    c: Ref,
    list: Vec<Ref>,
}
impl Args {
    unsafe fn new(c: Ref, n: usize, a: *const Ref) -> Self {
        let list = (0..n).map(|i| unsafe { *a.add(i) }).collect();
        Self { c, list }
    }
    fn num(&self, i: usize) -> f64 {
        self.list.get(i).map_or(0., |&v| unsafe { jsc::number(self.c, v) })
    }
    fn text(&self, i: usize) -> String {
        self.list.get(i).map_or_else(String::new, |&v| unsafe { jsc::text(self.c, v) })
    }
    /// Node ids are one larger on the JavaScript side.
    fn id(&self, i: usize) -> u32 {
        (self.num(i) as u32).wrapping_sub(1)
    }
}

enum Out {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    Numbers(Vec<f64>),
    Texts(Vec<String>),
}
impl Out {
    fn node(id: Option<u32>) -> Self {
        Self::Number(id.map_or(0., |i| f64::from(i) + 1.))
    }
    fn nodes(ids: &[u32]) -> Self {
        Self::Numbers(ids.iter().map(|&i| f64::from(i) + 1.).collect())
    }
    unsafe fn value(self, c: Ref) -> Ref {
        unsafe {
            match self {
                Self::Null => jsc::js_null(c),
                Self::Bool(v) => jsc::js_bool(c, v),
                Self::Number(v) => jsc::js_number(c, v),
                Self::Text(v) => jsc::js_text(c, &v),
                Self::Numbers(v) => jsc::js_array(c, &v.iter().map(|&v| jsc::js_number(c, v)).collect::<Vec<_>>()),
                Self::Texts(v) => jsc::js_array(c, &v.iter().map(|v| jsc::js_text(c, v)).collect::<Vec<_>>()),
            }
        }
    }
}

fn dom(v: &mut View, op: u32, a: &Args) -> Out {
    let id = a.id(1);
    let page = &mut v.page;
    match op {
        0 => Out::node(Some(page.dom.element(&a.text(2)))),
        1 => Out::node(Some(page.dom.text(&a.text(2)))),
        2 => page.dom.attr(id, &a.text(2)).map_or(Out::Null, |v| Out::Text(v.to_owned())),
        3 => {
            let name = a.text(2);
            page.dom.set_attr(id, &name, &a.text(3));
            if name == "src" {
                v.load_image(id);
            }
            Out::Null
        }
        4 => {
            page.dom.remove_attr(id, &a.text(2));
            Out::Null
        }
        5 => {
            let before = a.num(3) as u32;
            page.dom.insert(id, a.id(2), before.checked_sub(1));
            Out::Null
        }
        6 => {
            page.dom.detach(id);
            Out::Null
        }
        7 => {
            let before = a.num(2) as u32;
            page.dom.parse_into(id, before.checked_sub(1), &a.text(3));
            v.load_images(id);
            Out::Null
        }
        8 => Out::nodes(&page.dom.clear(id)),
        9 => {
            let text = a.text(2);
            if page.dom.as_element(id).is_some() {
                Out::nodes(&page.dom.set_content(id, &text))
            } else {
                page.dom.set_text(id, &text);
                Out::Numbers(Vec::new())
            }
        }
        10 => Out::Text(page.dom.content(id)),
        11 => Out::Text(page.dom.html(id)),
        12 => Out::node(page.dom.parent(id)),
        13 => Out::nodes(page.dom.children(id)),
        14 => Out::nodes(&page.query(id, &a.text(2), a.num(3) != 0.)),
        15 => Out::Bool(page.matches(id, &a.text(2))),
        16 => {
            page.update();
            Out::Numbers(page.rect(id).unwrap_or_default().map(f64::from).to_vec())
        }
        17 => {
            page.update();
            Out::Number(page.dom.as_element(id).map_or(0., |e| f64::from(e.scroll.1)))
        }
        18 => {
            page.update();
            page.scroll_to(id, None, Some(a.num(2) as f32));
            Out::Null
        }
        // -1 asks for the body, -2 for the focused element.
        19 => match a.num(1) as i32 {
            -1 => Out::node(Some(page.dom.body)),
            -2 => Out::node(page.dom.focus),
            _ => {
                let next = page.dom.get(id).map(|_| id);
                if page.dom.focus != next {
                    page.dom.focus = next;
                    page.dom.touch(Change::Style);
                    v.focus_changed();
                }
                Out::Null
            }
        },
        20 => match page.dom.get(id) {
            None => Out::Null,
            Some(_) => Out::Text(page.dom.tag(id).to_owned()),
        },
        21 => Out::Text(page.field_value(id)),
        22 => {
            page.set_value(id, &a.text(2));
            Out::Null
        }
        23 => Out::Bool(page.matches(id, ":checked")),
        24 => {
            if let Some(e) = page.dom.element_mut(id) {
                e.checked = Some(a.num(2) != 0.);
            }
            page.dom.touch(Change::Style);
            Out::Null
        }
        25 => {
            page.update();
            Out::Numbers(page.client_size(id).map(|v| f64::from(v.round())).to_vec())
        }
        26 => {
            if let Some(e) = page.dom.element_mut(id) {
                e.modal = a.num(2) != 0.;
            }
            page.dom.touch(Change::Style);
            Out::Null
        }
        27 => Out::Bool(css::media(&a.text(2), &page.view)),
        28 => Out::Numbers(page.media.images.get(&id).map_or(vec![0.; 2], |s| vec![f64::from(s.0), f64::from(s.1)])),
        29 => {
            page.update();
            page.reveal(id, &a.text(2));
            Out::Null
        }
        30 => Out::Number(page.generation as f64 + if page.dom.change.get() == Change::None { 0. } else { 1. }),
        31 => Out::Texts(page.dom.as_element(id).map_or(Vec::new(), |e| {
            e.attributes.iter().flat_map(|(k, v)| [k.to_string(), v.to_string()]).collect()
        })),
        32 => {
            let context = a.num(2) as u32;
            if context > 0 {
                v.canvas_of.insert(id, context);
                Out::Null
            } else {
                Out::Number(v.image_handle(id))
            }
        }
        33 => {
            page.update();
            Out::Number(page.styles.get(&(id, css::Pseudo::None)).map_or(0., |s| f64::from(s.text.spacing)))
        }
        34 => {
            page.update();
            let style = page.styles.get(&(id, css::Pseudo::None));
            Out::Text(style.and_then(|s| s.text.variables.get(&*a.text(2))).map_or(String::new(), |v| v.to_string()))
        }
        _ => Out::Null,
    }
}

unsafe extern "C" fn dom_call(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, _: *mut Ref) -> Ref {
    unsafe {
        let a = Args::new(c, n, a);
        let out = with(|v| dom(v, a.num(0) as u32, &a));
        out.value(c)
    }
}

unsafe extern "C" fn canvas_call(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, e: *mut Ref) -> Ref {
    unsafe {
        let args = Args::new(c, n, a);
        let id = args.num(1) as u32;
        match args.num(0) as u32 {
            0 => {
                let ops = jsc::floats(c, args.list[2], args.num(3) as usize);
                let text = args.text(4);
                with(|v| v.draw(id, &ops, &text));
                jsc::js_null(c)
            }
            1 => {
                let m = context::measure(&args.text(1), &args.text(2), args.num(3) as u8, args.num(4) as u8, args.num(5));
                Out::Numbers(m.unwrap_or_default().to_vec()).value(c)
            }
            2 => {
                let ops = jsc::floats(c, args.list[2], args.num(3) as usize);
                with(|v| v.extend_path(id, &ops));
                jsc::js_null(c)
            }
            3 => {
                let [x, y, w, h] = [2, 3, 4, 5].map(|i| args.num(i) as i32);
                let data = with(|v| v.contexts.get(&id).map(|c| c.0.read(x, y, w.max(0) as usize, h.max(0) as usize)));
                jsc::buffer(c, data.unwrap_or_default(), e)
            }
            4 => {
                let data = jsc::bytes(c, args.list[2]).to_vec();
                let [x, y, w] = [3, 4, 5].map(|i| args.num(i) as i32);
                with(|v| {
                    if let Some(t) = v.contexts.get_mut(&id) {
                        t.0.write(&data, x, y, w.max(1) as usize);
                        t.1 += 1;
                    }
                });
                jsc::js_null(c)
            }
            _ => {
                with(|v| v.contexts.remove(&id));
                jsc::js_null(c)
            }
        }
    }
}
/// Questions and effects of js/ui/input.js.
unsafe extern "C" fn input_call(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, _: *mut Ref) -> Ref {
    unsafe {
        let a = Args::new(c, n, a);
        let id = a.id(1);
        let out = with(|v| match a.num(0) as u32 {
            0 => Out::node(v.hit(a.num(1) as f32, a.num(2) as f32)),
            1 => {
                let node = v.page.dom.get(id).map(|_| id);
                v.point(node, a.num(2) as u32);
                Out::Null
            }
            2 => Out::Text(v.page.styles.get(&(id, css::Pseudo::None)).map_or("default".into(), |s| s.text.cursor.to_string())),
            3 => {
                v.page.place_caret(id, a.num(2) as f32);
                Out::Null
            }
            4 => Out::Number(v.page.edit.caret as f64),
            5 => {
                v.page.edit.caret = a.num(1) as usize;
                v.page.edit.preedit = a.text(2);
                v.page.edit.hidden = false;
                v.page.dom.touch(Change::Paint);
                Out::Null
            }
            _ => {
                let (dx, dy) = (a.num(2) as f32, a.num(3) as f32);
                if let Some(e) = v.page.scroller(id, dy) {
                    let at = v.page.dom.as_element(e).map_or((0., 0.), |e| e.scroll);
                    v.page.scroll_to(e, Some(at.0 + dx), Some(at.1 + dy));
                }
                Out::Null
            }
        });
        out.value(c)
    }
}
unsafe extern "C" fn style_call(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, _: *mut Ref) -> Ref {
    unsafe {
        let a = Args::new(c, n, a);
        with(|v| v.page.add_style(&a.text(0), &a.text(1)));
        jsc::js_null(c)
    }
}

/// Glue between the numbered callbacks and the names used by the scripts.
const GLUE: &str = "native.canvasKit={canvas:(...a)=>native.canvasCall(0,...a),measure:(...a)=>native.canvasCall(1,...a),\
path:(...a)=>native.canvasCall(2,...a),read:(...a)=>native.canvasCall(3,...a),\
write:(id,d,...a)=>native.canvasCall(4,id,d.buffer.slice(d.byteOffset,d.byteOffset+d.byteLength),...a),drop:id=>native.canvasCall(5,id)};\
globalThis.__metalStyle=native.style;native.media=q=>native.dom(27,0,q);\
['hit','hover','cursor','caret','caretAt','setCaret','scroll'].forEach((n,i)=>{native[n]=(...a)=>native.inputCall(i,...a)});";

/// Add the functions to an engine before its page bundle runs.
pub fn install(engine: &Engine) -> Result<(), String> {
    engine.function("dom", dom_call);
    engine.function("canvasCall", canvas_call);
    engine.function("inputCall", input_call);
    engine.function("style", style_call);
    engine.run(GLUE, "ui/glue")
}

