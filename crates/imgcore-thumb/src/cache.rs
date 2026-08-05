use crate::{ThumbResult, ThumbnailSize};
use imgcore_buffer::{ImageF32, SharedImage};
use lru::LruCache;
use parking_lot::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct CacheKey(pub Uuid, pub ThumbnailSize);

#[derive(Clone)]
pub struct ThumbnailCache {
    entries: Arc<Mutex<LruCache<CacheKey, Arc<ImageF32>>>>,
    /// 字节预算（原子，运行期可变——审计 F15 设置接线：加载持久化
    /// settings 后可调整 thumbnail_cache_mb）。
    budget_bytes: Arc<AtomicUsize>,
}

impl ThumbnailCache {
    pub fn new(budget_mb: u64) -> Self {
        Self::with_budget_bytes((budget_mb * 1024 * 1024) as usize)
    }

    /// 以精确字节数构造缓存（测试/细粒度配置用）。
    pub fn with_budget_bytes(budget_bytes: usize) -> Self {
        Self {
            // 条数上限放开（unbounded），总占用由 budget_bytes 字节预算约束
            // （审计 F24——原实现 LRU 容量硬编码 1024 条，预算形同虚设）。
            entries: Arc::new(Mutex::new(LruCache::unbounded())),
            budget_bytes: Arc::new(AtomicUsize::new(budget_bytes)),
        }
    }

    /// 调整字节预算（运行期生效：put 逐出判定按新预算执行；未提供时
    /// 保持构造值）。审计 F15——settings.thumbnail_cache_mb 经此接线。
    pub fn set_budget_bytes(&self, budget_bytes: usize) {
        self.budget_bytes.store(budget_bytes, Ordering::Relaxed);
    }

    /// 当前字节预算（供调用方读取生效配置）。
    pub fn budget_bytes(&self) -> usize {
        self.budget_bytes.load(Ordering::Relaxed)
    }

    pub fn get(&self, file_id: Uuid, size: ThumbnailSize) -> Option<SharedImage> {
        self.entries.lock().get(&CacheKey(file_id, size)).cloned()
    }

    /// 写入缓存：按字节预算约束总占用，超出预算时从最久未用开始逐出直到放下。
    /// 单图超过总预算时放弃缓存（生成结果仍可正常使用），不再报错（审计 F24）。
    pub fn put(&self, file_id: Uuid, size: ThumbnailSize, image: Arc<ImageF32>) -> ThumbResult<()> {
        let key = CacheKey(file_id, size);
        let budget = self.budget_bytes.load(Ordering::Relaxed);
        let bytes = image.len() * std::mem::size_of::<f32>();
        if bytes > budget {
            // 单图超过总预算：不缓存而非报错——调用方仍可直接使用该图
            return Ok(());
        }
        let mut cache = self.entries.lock();
        cache.push(key, image);
        // 总占用超出预算：逐出最久未用条目直至放下（新条目已是 MRU，不会先被逐出）
        while cache.len() > 1 && Self::used_locked(&cache) > budget {
            cache.pop_lru();
        }
        Ok(())
    }

    /// 统计当前缓存总字节占用（不拿锁的内部实现，供 put 逐出判断复用）。
    fn used_locked(cache: &LruCache<CacheKey, Arc<ImageF32>>) -> usize {
        cache
            .iter()
            .map(|(_, v)| v.len() * std::mem::size_of::<f32>())
            .sum()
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
        Self::used_locked(&self.entries.lock())
    }

    /// 当前缓存条目数（system_info 使用）。
    pub fn len(&self) -> usize {
        self.entries.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
