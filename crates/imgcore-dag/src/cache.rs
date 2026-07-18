use imgcore_buffer::SharedImage;
use lru::LruCache;
use serde::Serialize;

use crate::errors::{DagError, DagResult};
use crate::graph::NodeId;

#[derive(Serialize)]
pub struct NodeCache {
    #[serde(skip)]
    inner: LruCache<NodeId, Vec<SharedImage>>,
}

impl NodeCache {
    pub fn new(capacity: usize) -> DagResult<Self> {
        let inner = LruCache::new(
            capacity
                .try_into()
                .map_err(|_| DagError::Internal("capacity overflow".into()))?,
        );
        Ok(Self { inner })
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
