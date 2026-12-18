//! src/city.ts: only `unzip`, which the scene modules share. The map of
//! the old Tokyo edition in the same file is not part of the scene.
use flate2::read::MultiGzDecoder;
use std::cell::RefCell;
use std::io::Read;
use std::rc::Rc;

/// Reads a file of `public/` by its web path, such as `./data/seoul-dem.bin`.
pub type Source = Rc<dyn Fn(&str) -> Option<Vec<u8>>>;
thread_local!(static SOURCE: RefCell<Option<Source>> = const { RefCell::new(None) });
/// Where `fetch` looks. The app reads its bundle, tests read `public/`.
pub fn set_source(source: impl Fn(&str) -> Option<Vec<u8>> + 'static) {
    SOURCE.set(Some(Rc::new(source)));
}
/// Serve the files under a directory laid out like `public/`.
pub fn set_source_dir(root: impl Into<std::path::PathBuf>) {
    let root = root.into();
    set_source(move |file| std::fs::read(root.join(file)).ok());
}
/// The bytes of `fetch(file)`; `./` and `/` both mean the web root.
pub fn fetch(file: &str) -> Result<Vec<u8>, String> {
    let path = file.trim_start_matches("./").trim_start_matches('/');
    let source = SOURCE.with_borrow(Clone::clone).ok_or("no data source is set")?;
    source(path).ok_or_else(|| format!("{path} could not be read"))
}
pub fn unzip(file: &str) -> Result<Vec<u8>, String> {
    let packed = fetch(file)?;
    let mut out = vec![];
    MultiGzDecoder::new(&packed[..]).read_to_end(&mut out).map_err(|e| format!("{file}: {e}"))?;
    Ok(out)
}
