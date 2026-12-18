//! 화소 없이 온 캔버스 레코드를 앱의 2D 캔버스로 그린다.
use super::{scn, texture::Pixels};
use crate::canvas::{
    context::Context,
    replay::{Pictures, Replay},
    surface::Image,
};
use serde_json::Value;
use std::collections::HashMap;

/// 캔버스마다 그리던 상태를 남겨 다음 묶음의 명령을 이어 받는다.
#[derive(Default)]
pub struct Canvases {
    replays: HashMap<u32, (u32, u32, Replay)>,
}

struct Sources<'a> {
    canvases: &'a Canvases,
    files: &'a HashMap<u32, Pixels>,
    blob: &'a [u8],
}

impl Pictures for Sources<'_> {
    fn image(&self, id: u64) -> Option<Image> {
        let p = self.files.get(&(id as u32)).filter(|p| !p.half)?;
        let mut copy = Context::new(p.width as usize, p.height as usize);
        copy.write(&p.data, 0, 0, p.width as usize);
        Some(copy.surface.image())
    }
    fn canvas(&self, id: u64) -> Option<Image> {
        let (.., replay) = self.canvases.replays.get(&(id as u32))?;
        Some(replay.context.surface.image())
    }
    fn pixels(&self, data: &Value) -> Option<Vec<u8>> {
        let array: scn::Array = serde_json::from_value(data.clone()).ok()?;
        array.bytes(self.blob).ok().map(<[u8]>::to_vec)
    }
}

impl Canvases {
    pub fn draw(&mut self, image: &scn::Image, files: &HashMap<u32, Pixels>, blob: &[u8]) -> Result<Pixels, String> {
        let size = (image.width, image.height);
        let old = self.replays.remove(&image.id);
        let mut replay = match old {
            Some((w, h, replay)) if !image.reset && (w, h) == size => replay,
            _ => Replay::new(size.0 as usize, size.1 as usize, image.opaque),
        };
        let sources = Sources {
            canvases: self,
            files,
            blob,
        };
        let drawn = replay.run(&image.ops, &sources);
        let pixels = Pixels {
            width: size.0,
            height: size.1,
            half: false,
            data: replay.context.read(0, 0, size.0 as usize, size.1 as usize),
        };
        self.replays.insert(image.id, (size.0, size.1, replay));
        drawn.map(|()| pixels)
    }

    pub fn remove(&mut self, id: u32) {
        self.replays.remove(&id);
    }

    pub fn clear(&mut self) {
        self.replays.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_records_continue_the_drawing() {
        let record = |ops: Value, reset| {
            serde_json::from_value::<scn::Image>(serde_json::json!({
                "id": 4, "kind": "canvas", "width": 4, "height": 2, "pixels": null, "ops": ops, "reset": reset
            }))
            .unwrap()
        };
        let mut c = Canvases::default();
        let files = HashMap::new();
        let first = record(serde_json::json!([["=fillStyle", "#f00"], ["fillRect", 0, 0, 2, 2]]), false);
        let a = c.draw(&first, &files, &[]).unwrap();
        assert_eq!((&a.data[..4], &a.data[8..12]), (&[255, 0, 0, 255][..], &[0; 4][..]));
        // 채움색도 앞 묶음에서 이어진다.
        let b = c.draw(&record(serde_json::json!([["fillRect", 2, 0, 2, 2]]), false), &files, &[]).unwrap();
        assert_eq!(b.data, [255, 0, 0, 255].repeat(8));
        let d = c.draw(&record(serde_json::json!([]), true), &files, &[]).unwrap();
        assert!(d.data.iter().all(|v| *v == 0));
    }
}
