//! 다른 화질의 셰이더를 시스템의 캐시에 이미 넣었는지 적어 둔다. 그 셰이더는 화질을 바꿀 때 짧게 만들려고
//! 시스템의 캐시에만 남기는 것이라, 한 번 넣은 뒤에 켤 때마다 다시 만들면 버리는 일이 된다.
//!
//! 앱의 캐시 폴더에 줄 몇 개짜리 파일 하나를 둔다. 앱, 셰이더, GPU, OS 가운데 하나라도 다르면 줄의 이름이
//! 달라 쓰지 않는다. 파일이 없거나 깨졌으면 처음처럼 모두 만든다. 기록이 틀려도 그림은 같고, 화질을 바꿀 때
//! 앞의 화질로 달리는 동안이 길어질 뿐이다.
use super::warm::Entry;
use std::{
    ffi::{CStr, c_char, c_void},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::SystemTime,
};
use wgpu as g;

/// 시스템은 오래 쓰지 않은 캐시를 지울 수 있다. 이만큼 지나면 다시 만들어 넣는다.
const DAYS: u64 = 7;
/// 파일에 두는 줄의 수. 오래된 것부터 버린다. 한 줄은 40바이트를 넘지 않는다.
const LINES: usize = 8;

/// 줄에 있는 것을 모두 만들면 파일에 적는다. 하나라도 실패하거나 그 전에 앱이 끝나면 적지 않는다.
pub struct Mark {
    path: PathBuf,
    name: u64,
    left: AtomicUsize,
}

impl Mark {
    /// 하나를 끝냈다.
    pub fn one(&self) {
        if self.left.fetch_sub(1, Ordering::AcqRel) == 1 {
            // 적지 못하면 다음에 다시 만든다.
            _ = write(&self.path, self.name, today());
        }
    }
}

/// `later`에서 이번에 만들 것. 이미 캐시에 있으면 비어 있다.
pub fn rest(device: &g::Device, later: Vec<Entry>) -> (Vec<Entry>, Option<Arc<Mark>>) {
    let path = std::env::var_os("HOME").map(|home| Path::new(&home).join("Library/Caches/seoul-subway-simulator/shaders-filled"));
    match path {
        Some(path) if !later.is_empty() => sift(path, name(device, &later), later),
        _ => (later, None),
    }
}

fn sift(path: PathBuf, name: u64, later: Vec<Entry>) -> (Vec<Entry>, Option<Arc<Mark>>) {
    if lines(&path, today()).iter().any(|l| l.0 == name) {
        return (vec![], None);
    }
    let left = AtomicUsize::new(later.len());
    (later, Some(Arc::new(Mark { path, name, left })))
}

/// 시스템의 캐시가 그대로인지를 정하는 것들. 앱 묶음마다 캐시가 따로라 실행 파일의 자리도 넣는다.
fn name(device: &g::Device, later: &[Entry]) -> u64 {
    let exe = std::env::current_exe().unwrap_or_default();
    let size = std::fs::metadata(&exe).map_or(0, |m| m.len());
    let list = serde_json::to_string(later).expect("warm list");
    let shaders = super::ready::digest();
    seoul_shaders::program::hash(&[&exe.to_string_lossy(), &size.to_string(), &shaders.to_string(), &list, &device.adapter_info().name, &system()])
}

/// OS의 빌드 번호. OS가 바뀌면 Metal의 캐시도 새로 시작한다.
fn system() -> String {
    unsafe extern "C" {
        fn sysctlbyname(name: *const c_char, old: *mut c_void, length: *mut usize, new: *mut c_void, size: usize) -> i32;
    }
    let mut buffer = [0u8; 64];
    let mut length = buffer.len();
    // SAFETY: 시스템은 `length` 바이트까지만 쓴다.
    let failed = unsafe { sysctlbyname(c"kern.osversion".as_ptr(), buffer.as_mut_ptr().cast(), &mut length, std::ptr::null_mut(), 0) };
    let text = CStr::from_bytes_until_nul(&buffer).ok().filter(|_| failed == 0);
    text.map(|t| t.to_string_lossy().into_owned()).unwrap_or_default()
}

/// 1970년부터 센 날.
fn today() -> u64 {
    SystemTime::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_secs() / 86_400)
}

/// 아직 쓸 수 있는 줄의 이름과 적은 날. 읽을 수 없는 줄과 앞날의 줄은 없는 것으로 친다.
fn lines(path: &Path, today: u64) -> Vec<(u64, u64)> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let line = |l: &str| {
        let (name, day) = l.split_once(' ')?;
        Some((u64::from_str_radix(name, 16).ok()?, day.parse::<u64>().ok()?))
    };
    text.lines().filter_map(line).filter(|(_, day)| (*day..day.saturating_add(DAYS)).contains(&today)).collect()
}

fn write(path: &Path, name: u64, today: u64) -> std::io::Result<()> {
    let mut all = lines(path, today);
    all.retain(|l| l.0 != name);
    all.push((name, today));
    let text: String = all[all.len().saturating_sub(LINES)..].iter().map(|(name, day)| format!("{name:016x} {day}\n")).collect();
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    // 적다가 앱이 끝나도 반쪽 파일이 남지 않는다.
    let new = path.with_extension("new");
    std::fs::write(&new, text)?;
    std::fs::rename(new, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::warm::{Origin, order};

    fn place(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("shaders-filled-{}-{name}", std::process::id()));
        _ = std::fs::remove_dir_all(&folder);
        folder.join("deep/filled")
    }

    #[test]
    fn the_other_quality_is_made_once_and_only_when_all_of_it_is_done() {
        let path = place("once");
        let [_, later] = order(Origin::Native, false);
        let later = later[..3].to_vec();
        let (made, mark) = sift(path.clone(), 7, later.clone());
        let mark = mark.unwrap();
        assert_eq!(made, later);
        mark.one();
        mark.one();
        assert_eq!(sift(path.clone(), 7, later.clone()).0, later);
        mark.one();
        let (made, mark) = sift(path.clone(), 7, later.clone());
        assert!(made.is_empty() && mark.is_none());
        // 앱이나 GPU가 달라 이름이 다르면 모두 만든다.
        assert_eq!(sift(path, 8, later.clone()).0, later);
    }

    #[test]
    fn old_and_broken_lines_do_not_count() {
        let path = place("old");
        assert!(lines(&path, 100).is_empty());
        write(&path, 1, 100).unwrap();
        assert_eq!(lines(&path, 100 + DAYS - 1), [(1, 100)]);
        assert!(lines(&path, 100 + DAYS).is_empty());
        // 시계를 되돌렸다.
        assert!(lines(&path, 99).is_empty());
        std::fs::write(&path, "깨진 줄\n12\nzz 100\n2 x\n3 18446744073709551615\n4 100\n").unwrap();
        assert_eq!(lines(&path, 100), [(4, 100)]);
        std::fs::write(&path, [0xff, 0xfe, 0]).unwrap();
        assert!(lines(&path, 100).is_empty());
        write(&path, 5, 100).unwrap();
        assert_eq!(lines(&path, 100), [(5, 100)]);
    }

    #[test]
    fn the_file_stays_small() {
        let path = place("small");
        for name in 0..40 {
            write(&path, u64::MAX - name % 20, 100).unwrap();
        }
        let left: Vec<u64> = lines(&path, 100).into_iter().map(|l| u64::MAX - l.0).collect();
        assert_eq!(left, (12..20).collect::<Vec<_>>());
        assert!(std::fs::metadata(&path).unwrap().len() <= 40 * LINES as u64);
    }

    #[test]
    fn the_system_has_a_build_number() {
        assert!(!system().is_empty());
    }
}
