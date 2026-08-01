use crate::{ThumbError, ThumbResult, ThumbnailSize};
use imgcore_buffer::{ImageF32, SharedImage};
use lru::LruCache;
use parking_lot::Mutex;
use std::num::NonZeroUsize;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct CacheKey(pub Uuid, pub ThumbnailSize);

#[derive(Clone)]
pub struct ThumbnailCache {
    entries: Arc<Mutex<LruCache<CacheKey, Arc<ImageF32>>>>,
    budget_bytes: usize,
}

impl ThumbnailCache {
    pub fn new(budget_mb: u64) -> Self {
        let budget_bytes = (budget_mb * 1024 * 1024) as usize;
        let cap = NonZeroUsize::new(1024).expect("non-zero");
        Self {
            entries: Arc::new(Mutex::new(LruCache::new(cap))),
            budget_bytes,
        }
    }

    pub fn get(&self, file_id: Uuid, size: ThumbnailSize) -> Option<SharedImage> {
        self.entries.lock().get(&CacheKey(file_id, size)).cloned()
    }

    pub fn put(&self, file_id: Uuid, size: ThumbnailSize, image: Arc<ImageF32>) -> ThumbResult<()> {
        let key = CacheKey(file_id, size);
        let bytes = image.len() * std::mem::size_of::<f32>();
        if bytes > self.budget_bytes {
            return Err(ThumbError::OutOfMemory(bytes));
        }
        self.entries.lock().put(key, image);
        Ok(())
    }

    pub fn invalidate(&self, file_id: Uuid) {
        let mut cache = self.entries.lock();
        let keys: Vec<CacheKey> = cache
            .iter()
            .map(|(k, _)| *k)
            .filter(|k| k.0 == file_id)
            .collect();
        for k in keys {
            cache.pop(&k);
        }
    }

    pub fn used_bytes(&self) -> usize {
        self.entries.lock().iter().map(|(_, v)| v.len() * 4).sum()
    }

    /// 当前缓存条目数（system_info 使用）。
    pub fn len(&self) -> usize {
        self.entries.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
