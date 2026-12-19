//! Models on screen, with the signs each of them holds.
use super::build::Builder;
use crate::material::{Mat, Surfaces};
use crate::model::{Model, ModelId, SceneSink};
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;

pub struct Shown {
    pub id: ModelId,
    signs: Vec<Mat>,
}
impl Shown {
    pub fn new(mut model: Model, sink: &mut dyn SceneSink) -> Self {
        let signs = std::mem::take(&mut model.signs);
        Self { id: sink.insert(model), signs }
    }
    pub fn signs(&self) -> impl Iterator<Item = Mat> {
        self.signs.iter().copied()
    }
    pub fn remove(self, kit: &Surfaces, sink: &mut dyn SceneSink) {
        sink.remove(self.id);
        release(kit, &self.signs);
    }
}
/// For a model that was built in vain.
pub fn discard(kit: &Surfaces, model: &Model) {
    release(kit, &model.signs);
}
fn release(kit: &Surfaces, signs: &[Mat]) {
    signs.iter().for_each(|sign| kit.drop_sign(*sign));
}

/// Models of one kind that come and go with the viewer: built by `Builder`,
/// handed to the renderer, and released again.
pub struct Pieces<K> {
    kit: Arc<Surfaces>,
    builder: Builder<K, (), Model>,
    live: HashMap<K, Shown>,
}
impl<K: Copy + Eq + Hash + Send + 'static> Pieces<K> {
    pub fn new(kit: &Arc<Surfaces>, threads: usize, make: impl Fn(K) -> Model + Send + Sync + 'static) -> Self {
        Self { kit: kit.clone(), builder: Builder::new(threads, move |k, ()| make(k)), live: HashMap::new() }
    }
    /// Drop some keys and ask for others.
    pub fn change(&mut self, drop: impl IntoIterator<Item = K>, add: impl IntoIterator<Item = K>, sink: &mut dyn SceneSink) {
        for key in drop {
            if !self.builder.cancel(key)
                && let Some(live) = self.live.remove(&key)
            {
                live.remove(&self.kit, sink);
            }
        }
        for key in add {
            if !self.live.contains_key(&key) {
                self.builder.request(key, 0, ());
            }
        }
    }
    /// Show what has been finished, in the order asked for. With `wait`,
    /// everything is there afterwards, as for the first picture and for
    /// captures. Returns how many pieces arrived.
    pub fn collect(&mut self, wait: bool, sink: &mut dyn SceneSink) -> usize {
        let mut arrived = 0;
        while let Some((key, model)) = if wait { self.builder.wait() } else { self.builder.poll() } {
            self.live.insert(key, Shown::new(model, sink));
            arrived += 1;
        }
        for model in self.builder.take_discarded() {
            discard(&self.kit, &model);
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
        for (_, live) in self.live.drain() {
            live.remove(&self.kit, sink);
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
