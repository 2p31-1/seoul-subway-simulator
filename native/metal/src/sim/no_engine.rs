//! The iOS library does not link JavaScriptCore yet. Starting the page fails
//! there and the session keeps the native driving model.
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
        Err("JavaScriptCore가 연결되지 않은 빌드입니다.".into())
    }
    pub fn eval_bytes(&self, _: &str) -> Result<Vec<u8>, String> {
        Err("JavaScriptCore가 연결되지 않은 빌드입니다.".into())
    }
    pub fn eval_text(&self, _: &str) -> Result<String, String> {
        Err("JavaScriptCore가 연결되지 않은 빌드입니다.".into())
    }
}
pub unsafe fn number(_: Ref, _: Ref) -> f64 {
    f64::NAN
}
pub unsafe fn js_number(_: Ref, _: f64) -> Ref {
    std::ptr::null_mut()
}
