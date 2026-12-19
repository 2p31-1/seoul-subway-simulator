//! Models that come and go with the viewer, such as sections of track:
//! built by `Builder`, handed to the renderer, and released again.
use super::build::Builder;
use crate::material::{Mat, Surfaces};
use crate::model::{Model, ModelId, SceneSink};
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;

struct Live {
    id: ModelId,
    signs: Vec<Mat>,
}
pub struct Pieces<K> {
    kit: Arc<Surfaces>,
    builder: Builder<K, Model>,
    live: HashMap<K, Live>,
}
impl<K: Copy + Eq + Hash + Send + 'static> Pieces<K> {
    pub fn new(kit: &Arc<Surfaces>, threads: usize, make: impl Fn(K) -> Model + Send + Sync + 'static) -> Self {
        Self { kit: kit.clone(), builder: Builder::new(threads, make), live: HashMap::new() }
    }
    fn release(&self, signs: &[Mat]) {
        for sign in signs {
            self.kit.drop_sign(*sign);
        }
    }
    /// Drop some keys and ask for others.
    pub fn change(&mut self, drop: impl IntoIterator<Item = K>, add: impl IntoIterator<Item = K>, sink: &mut dyn SceneSink) {
        for key in drop {
            if !self.builder.cancel(key)
                && let Some(live) = self.live.remove(&key)
            {
                sink.remove(live.id);
                self.release(&live.signs);
            }
        }
        let add: Vec<K> = add.into_iter().filter(|k| !self.live.contains_key(k)).collect();
        self.builder.request(add);
    }
    /// Show what has been finished. With `wait`, everything asked for is
    /// there afterwards, as for the first picture and for captures. Returns
    /// how many pieces arrived.
    pub fn collect(&mut self, wait: bool, sink: &mut dyn SceneSink) -> usize {
        let mut arrived = 0;
        while let Some((key, mut model)) = if wait { self.builder.wait() } else { self.builder.poll() } {
            let signs = std::mem::take(&mut model.signs);
            self.live.insert(key, Live { id: sink.insert(model), signs });
            arrived += 1;
        }
        for model in self.builder.take_discarded() {
            self.release(&model.signs);
        }
        arrived
    }
    pub fn pending(&self) -> usize {
        self.builder.pending()
    }
    pub fn id(&self, key: K) -> Option<ModelId> {
        self.live.get(&key).map(|l| l.id)
    }
    /// Remove everything from the renderer.
    pub fn dispose(&mut self, sink: &mut dyn SceneSink) {
        for (_, live) in std::mem::take(&mut self.live) {
            sink.remove(live.id);
            self.release(&live.signs);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Matrix4;
    use crate::model::Instance;
    use std::collections::HashSet;

    #[derive(Default)]
    struct Shown {
        next: u64,
        ids: HashSet<u64>,
    }
    impl SceneSink for Shown {
        fn insert(&mut self, _: Model) -> ModelId {
            self.next += 1;
            self.ids.insert(self.next);
            ModelId(self.next)
        }
        fn remove(&mut self, id: ModelId) {
            assert!(self.ids.remove(&id.0), "removed twice");
        }
        fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
        fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
        fn write_instances(&mut self, _: ModelId, _: usize, _: usize, _: &[Instance]) {}
        fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
        fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
    }

    /// Two neighbours share a sign, as the 100 m marks do.
    #[test]
    fn pieces_and_their_signs_come_and_go() {
        let kit = Arc::new(Surfaces::open());
        let name = |k: i64| format!("test-mark-{}", k / 2);
        let make = {
            let kit = kit.clone();
            move |k: i64| {
                let sign = kit.set(&name(k), crate::material::Material::basic());
                kit.own_sign(sign);
                Model { signs: vec![sign], ..Model::default() }
            }
        };
        let mark = |k: i64| crate::material::mat(&name(k));
        let mut sink = Shown::default();
        let mut pieces = Pieces::new(&kit, 2, make);
        pieces.change([], 0..4, &mut sink);
        assert_eq!(pieces.collect(true, &mut sink), 4);
        assert_eq!((sink.ids.len(), pieces.pending()), (4, 0));
        pieces.change([0, 2, 3], [1, 4], &mut sink);
        pieces.collect(true, &mut sink);
        assert_eq!(sink.ids.len(), 2);
        assert!(pieces.id(0).is_none() && pieces.id(1).is_some() && pieces.id(4).is_some());
        assert!(kit.has(mark(0)) && !kit.has(mark(2)) && kit.has(mark(4)));
        // Change of mind at any moment, whether or not the work had begun.
        for _ in 0..50 {
            pieces.change([], 10..20, &mut sink);
            pieces.collect(false, &mut sink);
            pieces.change(10..20, [], &mut sink);
        }
        pieces.change([], [30], &mut sink);
        while pieces.collect(true, &mut sink) > 0 {}
        assert_eq!(sink.ids.len(), 3);
        pieces.dispose(&mut sink);
        assert!(sink.ids.is_empty());
        for k in [0, 1, 4, 30] {
            assert!(!kit.has(mark(k)), "{k}");
        }
    }
}
