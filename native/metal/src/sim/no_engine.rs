//! Without the feature `web-oracle` there is no JavaScript. Starting the page
//! fails and the earlier scenery (--legacy) keeps its own driving model.
use std::{ffi::c_void, path::Path};

pub type Ref = *mut c_void;
pub type Callback = unsafe extern "C" fn(Ref, Ref, Ref, usize, *const Ref, *mut Ref) -> Ref;

pub struct Engine;

impl Engine {
    pub fn new(_: &Path) -> Self {
        Self
    }
    pub fn function(&self, _: &str, _: Callback) {}
    pub fn run(&self, _: &str, _: &str) -> Result<(), String> {
        Err("웹 운행 코드가 없는 빌드입니다(기능 web-oracle).".into())
    }
    pub fn eval_bytes(&self, _: &str) -> Result<Vec<u8>, String> {
        Err("웹 운행 코드가 없는 빌드입니다(기능 web-oracle).".into())
    }
    pub fn eval_text(&self, _: &str) -> Result<String, String> {
        Err("웹 운행 코드가 없는 빌드입니다(기능 web-oracle).".into())
    }
}
pub unsafe fn number(_: Ref, _: Ref) -> f64 {
    f64::NAN
}
pub unsafe fn js_number(_: Ref, _: f64) -> Ref {
    std::ptr::null_mut()
}
