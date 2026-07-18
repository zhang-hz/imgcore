use imgcore_buffer::SharedImage;
use lru::LruCache;

use crate::graph::NodeId;

pub struct NodeCache {
    inner: LruCache<NodeId, Vec<SharedImage>>,
}

impl NodeCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: LruCache::new(capacity.try_into().unwrap()),
        }
    }

    pub fn put(&mut self, id: NodeId, outputs: Vec<SharedImage>) {
        self.inner.put(id, outputs);
    }

    pub fn get(&mut self, id: &NodeId) -> Option<&Vec<SharedImage>> {
        self.inner.get(id)
    }

    pub fn invalidate(&mut self, id: &NodeId) {
        self.inner.pop(id);
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }
}
