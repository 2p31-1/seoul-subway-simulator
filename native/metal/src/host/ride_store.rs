//! The trip to go on with, in a file of its own beside the settings. It is
//! written every few seconds, on a thread of its own so that no frame waits
//! for the disk. The app may be gone at any time: a new file takes the place
//! of the old one only when it is complete.
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread::JoinHandle,
};

#[derive(Default)]
struct Work {
    /// What to store next, or that there is nothing any more.
    next: Option<Option<String>>,
    busy: bool,
    over: bool,
}
type Shared = (Mutex<Work>, Condvar);

pub(crate) struct RideStore {
    /// None keeps nothing.
    path: Option<PathBuf>,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}
fn lock(shared: &Shared) -> MutexGuard<'_, Work> {
    shared.0.lock().unwrap_or_else(PoisonError::into_inner)
}

impl RideStore {
    /// `settings` is the file of the settings.
    pub fn beside(settings: Option<&Path>) -> Self {
        let path = settings.filter(|p| !p.as_os_str().is_empty()).map(|p| p.with_file_name("ride.json"));
        Self::at(path)
    }
    pub fn at(path: Option<PathBuf>) -> Self {
        Self { path, shared: Arc::default(), thread: None }
    }
    /// What was stored last, or nothing.
    pub fn read(&self) -> Option<String> {
        let bytes = fs::read(self.path.as_ref()?).ok()?;
        // Damaged text is thrown away by the reader.
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }
    pub fn keep(&mut self, trip: Option<String>) {
        let Some(path) = &self.path else { return };
        if self.thread.is_none() {
            let (path, shared) = (path.clone(), self.shared.clone());
            let thread = std::thread::Builder::new().name("ride store".into());
            self.thread = thread.spawn(move || write(&path, &shared)).ok();
        }
        lock(&self.shared).next = Some(trip);
        self.shared.1.notify_all();
    }
    /// Wait until all is on the disk.
    pub fn flush(&self) {
        if self.thread.is_none() {
            return;
        }
        let mut work = lock(&self.shared);
        while work.next.is_some() || work.busy {
            work = self.shared.1.wait(work).unwrap_or_else(PoisonError::into_inner);
        }
    }
}
impl Drop for RideStore {
    fn drop(&mut self) {
        lock(&self.shared).over = true;
        self.shared.1.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn write(path: &Path, shared: &Shared) {
    let mut work = lock(shared);
    loop {
        if let Some(trip) = work.next.take() {
            work.busy = true;
            drop(work);
            if let Err(e) = store(path, trip.as_deref()) {
                eprintln!("운행 저장: {e}");
            }
            work = lock(shared);
            work.busy = false;
            shared.1.notify_all();
        } else if work.over {
            return;
        } else {
            work = shared.1.wait(work).unwrap_or_else(PoisonError::into_inner);
        }
    }
}
fn store(path: &Path, trip: Option<&str>) -> io::Result<()> {
    let Some(trip) = trip else {
        return fs::remove_file(path).or_else(|e| if e.kind() == io::ErrorKind::NotFound { Ok(()) } else { Err(e) });
    };
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension("new");
    let mut file = fs::File::create(&new)?;
    file.write_all(trip.as_bytes())?;
    file.sync_all()?;
    fs::rename(new, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_trip_is_kept() {
        let folder = std::env::temp_dir().join(format!("ride-store-{}", std::process::id()));
        let settings = folder.join("settings.json");
        let open = || RideStore::beside(Some(&settings));
        let mut store = open();
        assert_eq!(store.read(), None);
        store.keep(None);
        for i in 0..50 {
            store.keep(Some(format!("{i}")));
        }
        store.flush();
        assert_eq!(open().read().as_deref(), Some("49"));
        // Half a file, as after a crash, does no harm to the last whole one.
        fs::write(folder.join("ride.new"), "{\"ver").unwrap();
        assert_eq!(open().read().as_deref(), Some("49"));
        store.keep(Some("50".into()));
        drop(store);
        assert_eq!(open().read().as_deref(), Some("50"));
        assert!(!folder.join("ride.new").exists());
        let mut store = open();
        store.keep(None);
        store.flush();
        assert_eq!(store.read(), None);
        fs::remove_dir_all(folder).unwrap();

        let mut nowhere = RideStore::beside(None);
        nowhere.keep(Some("1".into()));
        nowhere.flush();
        assert_eq!(nowhere.read(), None);
    }
}
