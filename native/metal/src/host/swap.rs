//! Ported scene code in place of web modules. While the web scene still
//! supplies the rest, every packet says which 60 m chunks and stations must
//! be present (`native`, see docs/metal-parity/host.md). This keeps the
//! models in the renderer in step with that list and builds them on
//! worker threads, a little ahead of the train.
use seoul_port::model::{Model, ModelId, SceneSink};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

/// The field `native` of a packet.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Wanted {
    pub modules: Vec<String>,
    /// Chunk numbers in the order the web added them; chunk `i` starts at
    /// `i * 60` metres.
    #[serde(default)]
    pub track: Vec<i64>,
    /// Indices of the stations that are complete.
    #[serde(default)]
    pub stations: Vec<i64>,
    /// Present when the trip is new.
    #[serde(default)]
    pub trip: Option<Trip>,
}
/// What the web passed to `departure` of network.ts.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Trip {
    pub key: String,
    pub index: usize,
    pub dir: i32,
    #[serde(default)]
    pub vehicle: Option<String>,
    #[serde(default)]
    pub booking: Option<Booked>,
}
/// A train of the timetable: `runs[run]` of the file for that day.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Booked {
    pub day: u32,
    pub run: usize,
    /// Which call of the run the trip starts from.
    pub at: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    Track(i64),
    Station(i64),
}

/// Makes the models of one trip. Called from several threads at once.
/// None when the port has nothing for a piece.
pub type Build = Arc<dyn Fn(Piece) -> Option<Model> + Send + Sync>;
/// Prepares a trip. Called on a worker thread.
pub type Open = Arc<dyn Fn(&Trip) -> Result<Build, String> + Send + Sync>;

enum State {
    Asked,
    Ready(Option<Model>),
    Shown(Option<ModelId>),
}
struct Done {
    trip: u64,
    piece: Piece,
    result: Result<Option<Model>, String>,
}
/// Chunks built beyond the last one on either side.
const AHEAD: i64 = 2;

pub struct Swap {
    open: Open,
    trip: u64,
    queue: Option<Sender<Piece>>,
    done: (Sender<Done>, Receiver<Done>),
    pieces: HashMap<Piece, State>,
    threads: usize,
    /// Failures since the last look. A failed piece stays empty.
    pub errors: Vec<String>,
}

impl Swap {
    pub fn new(open: Open) -> Self {
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        let threads = (cores / 2).clamp(1, 4);
        Self { open, trip: 0, queue: None, done: channel(), pieces: HashMap::new(), threads, errors: vec![] }
    }

    /// Follow the list of a packet. `wait` blocks until everything in it is
    /// built, for the first frame of a trip and for captures. Returns
    /// whether the sink now holds everything wanted.
    pub fn apply(&mut self, wanted: Option<&Wanted>, sink: &mut dyn SceneSink, wait: bool) -> bool {
        let Some(wanted) = wanted else {
            self.clear(sink);
            return true;
        };
        if let Some(trip) = &wanted.trip {
            self.clear(sink);
            self.start(trip.clone());
        }
        let has = |name: &str| wanted.modules.iter().any(|m| m == name);
        let mut now = vec![];
        let mut near = vec![];
        if has("track") {
            now.extend(wanted.track.iter().copied().map(Piece::Track));
            if let (Some(first), Some(last)) = (wanted.track.iter().min(), wanted.track.iter().max()) {
                near.extend((1..=AHEAD).flat_map(|i| [last + i, first - i]).map(Piece::Track));
            }
        }
        if has("stations") {
            now.extend(wanted.stations.iter().copied().map(Piece::Station));
        }
        let keep: HashSet<Piece> = now.iter().chain(&near).copied().collect();
        let shown: HashSet<Piece> = now.iter().copied().collect();
        self.pieces.retain(|piece, state| {
            if let State::Shown(id) = state
                && !shown.contains(piece)
            {
                if let Some(id) = id {
                    sink.remove(*id);
                }
                return false;
            }
            keep.contains(piece)
        });
        for piece in now.iter().chain(&near) {
            if !self.pieces.contains_key(piece)
                && self.queue.as_ref().is_some_and(|q| q.send(*piece).is_ok())
            {
                self.pieces.insert(*piece, State::Asked);
            }
        }
        while let Ok(done) = self.done.1.try_recv() {
            self.receive(done);
        }
        // In the order of the list: it settles ties between transparent
        // surfaces, as the order of adding does on the web.
        for piece in now {
            while wait && matches!(self.pieces.get(&piece), Some(State::Asked)) {
                match self.done.1.recv() {
                    Ok(done) => self.receive(done),
                    Err(_) => return false,
                }
            }
            match self.pieces.get_mut(&piece) {
                Some(state @ State::Ready(_)) => {
                    let State::Ready(model) = std::mem::replace(state, State::Shown(None)) else { unreachable!() };
                    *state = State::Shown(model.map(|m| sink.insert(m)));
                }
                Some(State::Shown(_)) => {}
                Some(State::Asked) | None => return false,
            }
        }
        true
    }

    fn receive(&mut self, done: Done) {
        if done.trip != self.trip {
            return;
        }
        let model = done.result.unwrap_or_else(|e| {
            self.errors.push(format!("{:?}: {e}", done.piece));
            None
        });
        // A piece no longer asked for has left the table.
        if let Some(state @ State::Asked) = self.pieces.get_mut(&done.piece) {
            *state = State::Ready(model);
        }
    }

    fn clear(&mut self, sink: &mut dyn SceneSink) {
        for (_, state) in self.pieces.drain() {
            if let State::Shown(Some(id)) = state {
                sink.remove(id);
            }
        }
        self.queue = None;
        self.trip += 1;
    }

    fn start(&mut self, trip: Trip) {
        let (queue, inbox) = channel::<Piece>();
        self.queue = Some(queue);
        let inbox = Arc::new(Mutex::new(inbox));
        // Whichever thread comes first prepares the trip, the others wait.
        let build = Arc::new(std::sync::OnceLock::<Result<Build, String>>::new());
        let trip = Arc::new(trip);
        for i in 0..self.threads {
            let (inbox, build, trip) = (inbox.clone(), build.clone(), trip.clone());
            let (open, done, number) = (self.open.clone(), self.done.0.clone(), self.trip);
            let work = move || {
                loop {
                    // The lock is released before the work starts.
                    let next = inbox.lock().unwrap().recv();
                    let Ok(piece) = next else { return };
                    let build = build.get_or_init(|| guard(|| open(&trip)).and_then(|r| r));
                    let result = match build {
                        Ok(build) => guard(|| build(piece)),
                        Err(e) => Err(e.clone()),
                    };
                    if done.send(Done { trip: number, piece, result }).is_err() {
                        return;
                    }
                }
            };
            std::thread::Builder::new()
                .name(format!("scene-{i}"))
                .stack_size(8 << 20)
                .spawn(work)
                .expect("장면 작업 스레드");
        }
    }
}

/// Unported functions are `todo!()`; they must not take the app down.
fn guard<T>(call: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(call)).map_err(|e| {
        let text = e.downcast_ref::<String>().map(String::as_str);
        text.or(e.downcast_ref::<&str>().copied()).unwrap_or("panic").to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use seoul_port::geom::Matrix4;
    use seoul_port::model::{Instance, Node};

    /// Remembers the chunk number stored in the place of a second node.
    #[derive(Default)]
    struct Shelf {
        next: u64,
        models: Vec<(u64, i64)>,
    }
    impl Shelf {
        fn numbers(&self) -> Vec<i64> {
            self.models.iter().map(|m| m.1).collect()
        }
    }
    impl SceneSink for Shelf {
        fn insert(&mut self, model: Model) -> ModelId {
            self.next += 1;
            self.models.push((self.next, model.nodes[1].local.elements[12] as i64));
            ModelId(self.next)
        }
        fn remove(&mut self, id: ModelId) {
            let at = self.models.iter().position(|m| m.0 == id.0).expect("없는 모델 삭제");
            self.models.remove(at);
        }
        fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
        fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn write_instances(&mut self, _: ModelId, _: usize, _: usize, _: &[Instance]) {}
        fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
        fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
    }
    fn model(number: i64) -> Model {
        let mut m = Model::default();
        let mut local = Matrix4::new();
        local.elements[12] = number as f64;
        m.nodes.push(Node { parent: Some(0), local, visible: true });
        m
    }
    fn swap() -> Swap {
        Swap::new(Arc::new(|trip| {
            let base = trip.index as i64;
            if trip.key != "K3" {
                return Err("노선 없음".into());
            }
            Ok(Arc::new(move |piece| match piece {
                // Later chunks finish first.
                Piece::Track(i) => {
                    std::thread::sleep(std::time::Duration::from_millis((10 - i).clamp(0, 10) as u64));
                    assert!(i != 13, "나쁜 칸");
                    (i != 4).then(|| model(base + i))
                }
                Piece::Station(i) => Some(model(base + 1000 + i)),
            }))
        }))
    }
    fn wanted(track: &[i64], base: Option<i64>) -> Wanted {
        Wanted {
            modules: vec!["track".into()],
            track: track.into(),
            stations: vec![7],
            trip: base.map(|base| Trip { key: "K3".into(), index: base as usize, dir: 1, ..Trip::default() }),
        }
    }

    #[test]
    fn models_follow_the_list_in_its_order() {
        let (mut swap, mut shelf) = (swap(), Shelf::default());
        assert!(swap.apply(Some(&wanted(&[1, 2, 3, 4, 5], Some(100))), &mut shelf, true));
        // Chunk 4 is empty; stations are not replaced.
        assert_eq!(shelf.numbers(), [101, 102, 103, 105]);
        assert!(swap.apply(Some(&wanted(&[3, 4, 5, 6], None)), &mut shelf, true));
        assert_eq!(shelf.numbers(), [103, 105, 106]);
        // Going back builds a chunk again.
        assert!(swap.apply(Some(&wanted(&[3, 4, 5, 1], None)), &mut shelf, true));
        assert_eq!(shelf.numbers(), [103, 105, 101]);
        let mut both = wanted(&[3], Some(200));
        both.modules.push("stations".into());
        assert!(swap.apply(Some(&both), &mut shelf, true));
        assert_eq!(shelf.numbers(), [203, 1207]);
        assert!(swap.errors.is_empty());
        assert!(swap.apply(None, &mut shelf, false));
        assert!(shelf.numbers().is_empty());
    }

    #[test]
    fn reads_the_field_of_a_packet() {
        let text = r#"{"modules":["track"],"track":[-1,0],"stations":[3],
            "trip":{"key":"K1","index":4,"dir":-1,"vehicle":null,"booking":{"day":0,"run":12,"at":2}}}"#;
        let w: Wanted = serde_json::from_str(text).unwrap();
        assert_eq!(w.track, [-1, 0]);
        assert_eq!(w.trip.unwrap().booking, Some(Booked { day: 0, run: 12, at: 2 }));
    }

    #[test]
    fn frames_do_not_wait() {
        let (mut swap, mut shelf) = (swap(), Shelf::default());
        assert!(!swap.apply(Some(&wanted(&[1, 2], Some(0))), &mut shelf, false));
        let start = std::time::Instant::now();
        while !swap.apply(Some(&wanted(&[1, 2], None)), &mut shelf, false) {
            assert!(start.elapsed().as_secs() < 20);
            std::thread::yield_now();
        }
        assert_eq!(shelf.numbers(), [1, 2]);
    }

    #[test]
    fn a_failed_piece_is_reported_and_the_rest_goes_on() {
        let (mut swap, mut shelf) = (swap(), Shelf::default());
        assert!(swap.apply(Some(&wanted(&[12, 13, 14], Some(0))), &mut shelf, true));
        assert_eq!(shelf.numbers(), [12, 14]);
        assert!(swap.errors.len() == 1 && swap.errors[0].contains("나쁜 칸"), "{:?}", swap.errors);
        let bad = Wanted { trip: Some(Trip::default()), ..wanted(&[1], None) };
        assert!(swap.apply(Some(&bad), &mut shelf, true));
        assert!(shelf.numbers().is_empty() && swap.errors.iter().any(|e| e.contains("노선 없음")));
    }
}
