use imgcore_buffer::SharedImage;
use lru::LruCache;
use serde::Serialize;

use crate::errors::{DagError, DagResult};
use crate::graph::NodeId;

/// An LRU cache mapping node IDs to their computed output images.
#[derive(Serialize)]
pub struct NodeCache {
    #[serde(skip)]
    inner: LruCache<NodeId, Vec<SharedImage>>,
}

impl NodeCache {
    /// Create a new `NodeCache` with the given capacity.
    ///
    /// Returns `DagError::Internal` if the capacity overflows.
    pub fn new(capacity: usize) -> DagResult<Self> {
        let inner = LruCache::new(
            capacity
                .try_into()
                .map_err(|_| DagError::Internal("capacity overflow".into()))?,
        );
        Ok(Self { inner })
    }

    /// Insert or update the cached outputs for a node.
    pub fn put(&mut self, id: NodeId, outputs: Vec<SharedImage>) {
        self.inner.put(id, outputs);
    }

    /// Get a reference to the cached outputs for a node, if present.
    pub fn get(&mut self, id: &NodeId) -> Option<&Vec<SharedImage>> {
        self.inner.get(id)
    }

    /// Remove the cached outputs for a node.
    pub fn invalidate(&mut self, id: &NodeId) {
        self.inner.pop(id);
    }

    /// Clear all cached data.
    pub fn clear(&mut self) {
        self.inner.clear();
    }
}
