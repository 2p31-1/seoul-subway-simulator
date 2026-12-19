//! 사진을 그리는 스레드 밖에서 푼다. 새 칸이 처음 쓰는 재질 사진 때문에 화면이 멈추지 않게 한다.
use super::texture::{self, Pixels};
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
};

const WORKERS: usize = 4;

type Answer = (String, Result<Pixels, String>);

pub struct Photos {
    ask: mpsc::Sender<String>,
    got: mpsc::Receiver<Answer>,
    pending: HashSet<String>,
}

impl Photos {
    /// `public` 아래의 파일을 푸는 일꾼을 띄운다. 값을 버리면 일꾼도 끝난다.
    pub fn new(public: PathBuf) -> Self {
        let (ask, asked) = mpsc::channel::<String>();
        let (give, got) = mpsc::channel();
        let asked = Arc::new(Mutex::new(asked));
        for k in 0..WORKERS {
            let (asked, give, public) = (asked.clone(), give.clone(), public.clone());
            let work = move || {
                loop {
                    let next = asked.lock().unwrap().recv();
                    let Ok(path) = next else {
                        return;
                    };
                    let pixels = texture::open(&public, &path);
                    if give.send((path, pixels)).is_err() {
                        return;
                    }
                }
            };
            std::thread::Builder::new()
                .name(format!("photo {k}"))
                .spawn(work)
                .expect("photo decoder");
        }
        Self {
            ask,
            got,
            pending: HashSet::new(),
        }
    }

    pub fn request(&mut self, path: &str) {
        if self.pending.insert(path.into()) {
            self.ask.send(path.into()).expect("photo decoder");
        }
    }

    /// 다 푼 사진을 모은다. `wait`이면 부탁한 것이 모두 올 때까지 기다린다.
    pub fn collect(&mut self, wait: bool) -> Vec<Answer> {
        let mut out = vec![];
        while !self.pending.is_empty() {
            let next = if wait { self.got.recv().ok() } else { self.got.try_recv().ok() };
            let Some(answer) = next else {
                break;
            };
            self.pending.remove(&answer.0);
            out.push(answer);
        }
        out
    }

    pub fn pending(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_photo_is_decoded_once_and_errors_come_back() {
        let folder = std::env::temp_dir().join(format!("photos-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        image::RgbaImage::from_pixel(2, 1, image::Rgba([9, 8, 7, 255])).save(folder.join("a.png")).unwrap();
        let mut photos = Photos::new(folder.clone());
        for name in ["a.png", "a.png", "missing.png"] {
            photos.request(name);
        }
        assert_eq!(photos.pending(), 2);
        let mut answers = photos.collect(true);
        answers.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(answers.len(), 2);
        assert_eq!(answers[0].1.as_ref().unwrap().data, [9, 8, 7, 255].repeat(2));
        assert!(answers[1].1.is_err());
        assert_eq!(photos.pending(), 0);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
