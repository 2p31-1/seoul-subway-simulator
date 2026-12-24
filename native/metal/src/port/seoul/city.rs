//! The data files of `native/assets/`, as `unzip` in `src/city.ts` reads them. The
//! map of the old Tokyo edition in the same file is not part of the scene.
use flate2::read::MultiGzDecoder;
use std::io::Read;
use std::path::PathBuf;
use std::sync::RwLock;

type Source = Box<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync>;
static SOURCE: RwLock<Option<Source>> = RwLock::new(None);
/// Where files come from, by their path below `native/assets/`. Set it once at
/// start; every thread reads the same one.
pub fn set_source(source: impl Fn(&str) -> Option<Vec<u8>> + Send + Sync + 'static) {
    *SOURCE.write().unwrap() = Some(Box::new(source));
}
/// Read below a directory laid out like `native/assets/`.
pub fn set_source_dir(root: impl Into<PathBuf>) {
    let root = root.into();
    set_source(move |file| std::fs::read(root.join(file)).ok());
}
/// A file as it is, such as `data/seoul-campus.json`.
pub fn read(file: &str) -> Result<Vec<u8>, String> {
    #[cfg(test)]
    if SOURCE.read().unwrap().is_none() {
        set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets"));
    }
    let source = SOURCE.read().unwrap();
    let source = source.as_ref().ok_or("no data source is set")?;
    source(file).ok_or_else(|| format!("{file} could not be read"))
}
/// A gzip file, unpacked.
pub fn unzip(file: &str) -> Result<Vec<u8>, String> {
    let packed = read(file)?;
    let mut out = vec![];
    MultiGzDecoder::new(&packed[..]).read_to_end(&mut out).map_err(|e| format!("{file}: {e}"))?;
    Ok(out)
}
