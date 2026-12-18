//! `getImageData` and `measureText` for canvases which only exist as recorded
//! operations. Both use the canvas which later replays them.
//!
//! The scene code adds grain to a few drawn textures. It reads them back
//! while drawing, before the operations reach the renderer.
use super::jsc::{Ref, argument, buffer, js_array, js_null, js_number, number, text, throw};
use crate::canvas::{
    context,
    replay::{Pictures, Replay},
    surface::Image,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Drawing {
    width: usize,
    height: usize,
    #[serde(default)]
    opaque: bool,
    ops: Vec<Value>,
}

/// The first drawing is the one to read. The others are drawn into it.
struct Drawings(Vec<Drawing>);

impl Drawings {
    fn draw(&self, n: usize) -> Result<Replay, String> {
        let d = self.0.get(n).ok_or("없는 캔버스")?;
        let mut replay = Replay::new(d.width, d.height, d.opaque);
        replay.run(&d.ops, self)?;
        Ok(replay)
    }
}

impl Pictures for Drawings {
    fn image(&self, _: u64) -> Option<Image> {
        None
    }
    fn canvas(&self, id: u64) -> Option<Image> {
        Some(self.draw(id as usize).ok()?.context.surface.image())
    }
    fn pixels(&self, data: &Value) -> Option<Vec<u8>> {
        data.as_array()?.iter().map(|v| Some(v.as_u64()? as u8)).collect()
    }
}

fn read(drawings: &str, [x, y, w, h]: [f64; 4]) -> Result<Vec<u8>, String> {
    let list = Drawings(serde_json::from_str(drawings).map_err(|e| e.to_string())?);
    let side = |v: f64| (1. ..=8192.).contains(&v).then_some(v as usize).ok_or("캔버스 화소의 크기");
    Ok(list.draw(0)?.context.read(x as i32, y as i32, side(w)?, side(h)?))
}

/// `native.paint(drawings, x, y, w, h)`
pub unsafe extern "C" fn paint(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, e: *mut Ref) -> Ref {
    unsafe {
        let place = [1, 2, 3, 4].map(|i| number(c, argument(c, n, a, i)));
        match read(&text(c, argument(c, n, a, 0)), place) {
            Ok(data) => buffer(c, data, e),
            Err(x) => throw(c, &format!("캔버스 화소 읽기 실패: {x}"), e),
        }
    }
}

/// `native.measure(font, text, align, baseline, spacing)`, the seven numbers of `context::measure`.
pub unsafe extern "C" fn measure(c: Ref, _: Ref, _: Ref, n: usize, a: *const Ref, _: *mut Ref) -> Ref {
    unsafe {
        let word = |i| text(c, argument(c, n, a, i));
        let place = |i| number(c, argument(c, n, a, i)) as u8;
        match context::measure(&word(0), &word(1), place(2), place(3), number(c, argument(c, n, a, 4))) {
            Some(m) => js_array(c, &m.map(|v| js_number(c, v))),
            None => js_null(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_has_been_drawn() {
        let drawings = r##"[
            {"width":4,"height":2,"ops":[["=fillStyle","#102030"],["fillRect",0,0,4,2],["drawImage",{"canvas":1},2,0]]},
            {"width":2,"height":2,"ops":[["putImageData",{"pixels":{"width":1,"height":1,"data":[9,8,7,255]}},0,0]]}
        ]"##;
        let row = read(drawings, [1., 0., 3., 1.]).unwrap();
        assert_eq!(row, [16, 32, 48, 255, 9, 8, 7, 255, 16, 32, 48, 255]);
        assert!(read("[]", [0., 0., 1., 1.]).is_err());
    }
}
