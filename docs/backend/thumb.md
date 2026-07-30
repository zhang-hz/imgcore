# imgcore-thumb：LRU 缓存、异步生成与失效策略

## 概述

`imgcore-thumb` 是 PhotoPipeline 的缩略图管理系统，负责高效的缩略图生成、缓存和失效。在照片管理应用中，用户可能浏览数千张照片的缩略图——如果每张都解码完整图像再缩放到预览尺寸，性能将完全不可接受。缩略图模块通过多级缓存、延迟生成和智能失效策略，确保文件浏览器和胶片条（filmstrip）的流畅滚动体验。

缩略图系统是 PhotoPipeline 中对吞吐和延迟要求最苛刻的子系统之一：用户滚动文件列表时，最多可能有数十个缩略图在几百毫秒内被请求，系统需要在不阻塞 UI 的情况下快速响应。

## 整体架构

```mermaid
flowchart TD
    subgraph "imgcore-thumb"
        TM[ThumbnailManager]
        CACHE[Cache 层级]
        GEN[Generator 引擎]
        INV[Invalidation 失效策略]
    end

    subgraph "缓存层级"
        MEM["L1: 内存 LRU<br/>~500 MB"]
        DISK["L2: 磁盘缓存<br/>~10 GB"]
    end

    subgraph "外部依赖"
        IO[imgcore-io<br/>解码器]
        TASKS[imgcore-tasks<br/>异步调度]
        STATE[imgcore-state<br/>文件库]
        TUI[imgcore-tui<br/>胶片条/文件列表]
    end

    TUI -->|请求缩略图| TM
    TM -->|查找| MEM
    MEM -->|未命中| DISK
    DISK -->|未命中| GEN
    GEN -->|解码 + 缩放| IO
    GEN -->|存储| MEM
    GEN -->|存储| DISK
    TM -->|返回| TUI

    STATE -->|文件变更通知| INV
    INV -->|标记失效| MEM
    INV -->|标记失效| DISK
    TASKS -->|后台生成| GEN
```

## ThumbnailManager

`ThumbnailManager` 是外部模块使用的唯一入口：

```rust
pub struct ThumbnailManager {
    /// 内存缓存
    mem_cache: Arc<RwLock<MemCache>>,
    /// 磁盘缓存
    disk_cache: Arc<DiskCache>,
    /// 生成引擎
    generator: Arc<GeneratorEngine>,
    /// 待处理的请求队列（去重）
    pending: Arc<RwLock<HashMap<RequestKey, Vec<PendingCallback>>>>,
    /// 任务管理器引用
    task_mgr: TaskManager,
}

impl ThumbnailManager {
    /// 创建缩略图管理器
    pub fn new(config: ThumbConfig, task_mgr: TaskManager) -> Self;

    /// 请求缩略图（异步，通过回调返回）
    pub fn request(
        &self,
        path: &Path,
        size: ThumbSize,
        format: ThumbFormat,
        callback: Box<dyn FnOnce(Result<Thumbnail, ThumbError>) + Send>,
    ) -> RequestHandle;

    /// 同步请求缩略图（仅在缓存命中时快速返回）
    pub fn request_sync(
        &self,
        path: &Path,
        size: ThumbSize,
    ) -> Result<Option<Thumbnail>, ThumbError>;

    /// 预生成缩略图（后台批量生成）
    pub fn pregenerate(
        &self,
        paths: &[PathBuf],
        size: ThumbSize,
    ) -> Vec<RequestHandle>;

    /// 标记失效（当源文件变更时）
    pub fn invalidate(&self, path: &Path);

    /// 清空缓存的缩略图
    pub fn clear(&self);

    /// 获取缓存统计信息
    pub fn stats(&self) -> CacheStats;
}
```

### ThumbSize 和 ThumbFormat

```rust
pub struct ThumbSize {
    pub width: u32,
    pub height: u32,
}

impl ThumbSize {
    pub const SMALL: Self = Self { width: 120, height: 120 };   // 文件列表缩略图
    pub const MEDIUM: Self = Self { width: 240, height: 240 };  // 胶片条
    pub const LARGE: Self = Self { width: 480, height: 480 };   // 预览窗格
    pub const XLARGE: Self = Self { width: 960, height: 960 };  // 全屏浏览器
}

pub enum ThumbFormat {
    /// JPEG 编码的缩略图（存储用）
    Jpeg { quality: u8 },
    /// 原始像素数据（内存用）
    RawRgba,
    /// WebP 编码（存储用，更小体积）
    WebP { quality: u8 },
}
```

## 内存缓存（L1）

### LRU 实现

内存缓存使用"最近最少使用"（LRU）淘汰策略，基于 `lru` crate 封装：

```rust
pub struct MemCache {
    cache: LruCache<CacheKey, CacheEntry>,
    current_size: usize,
    max_size: usize,
    hits: AtomicU64,
    misses: AtomicU64,
}

pub struct CacheEntry {
    pub thumbnail: Thumbnail,
    pub last_access: Instant,
    pub access_count: u64,
}

#[derive(Hash, Eq, PartialEq, Clone)]
pub struct CacheKey {
    pub path: PathBuf,
    pub size: ThumbSize,
    pub format: ThumbFormat,
    /// 文件修改时间（用于有效性验证）
    pub file_modified: SystemTime,
    pub file_size: u64,
}
```

### 内存预算

```rust
impl MemCache {
    pub fn new(max_bytes: usize) -> Self {
        Self {
            cache: LruCache::unbounded(), // 手动控制容量
            current_size: 0,
            max_size: max_bytes,
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
        }
    }

    fn evict_if_needed(&mut self, needed: usize) {
        while self.current_size + needed > self.max_size {
            if let Some((_key, entry)) = self.cache.pop_lru() {
                self.current_size -= entry.thumbnail.data.len();
            } else {
                break;
            }
        }
    }
}
```

内存预算默认 500MB，可在设置中调整。内存不足时主动淘汰最久未访问的条目。

### 缓存条目生命周期

1. **热（Hot）**：最近 5 秒内被访问，驻留在 LRU 头部，不会被淘汰。
2. **温（Warm）**：5 - 60 秒内被访问，正常 LRU 行为。
3. **冷（Cold）**：超过 60 秒未访问，在内存压力下首先被淘汰。
4. **陈旧（Stale）**：源文件的 `modified_at` 已变更，标记为失效，下次请求时重新生成。

## 磁盘缓存（L2）

### 存储布局

磁盘缓存将缩略图存储在应用数据目录下的 `thumb_cache/` 子目录中：

```
~/.cache/photopipeline/thumb_cache/
├── 120/                  # 小尺寸
│   ├── a1/b2/sha256hash1.jpg
│   ├── c3/d4/sha256hash2.jpg
│   └── ...
├── 240/                  # 中尺寸
│   └── ...
├── 480/                  # 大尺寸
│   └── ...
└── cache_index.json      # 缓存索引（快速查找）
```

路径使用源文件路径的 SHA-256 前 4 个字符作为两级目录，避免单目录文件过多。

### DiskCache

```rust
pub struct DiskCache {
    cache_dir: PathBuf,
    index: RwLock<HashMap<CacheKey, DiskCacheEntry>>,
    current_size: AtomicU64,
    max_size: u64,
}

pub struct DiskCacheEntry {
    pub file_path: PathBuf,
    pub file_size: u64,
    pub created_at: DateTime<Utc>,
    pub last_access: DateTime<Utc>,
    pub source_modified: SystemTime,
    pub source_size: u64,
}
```

### 淘汰策略

磁盘缓存使用"大小加权 LRU + 时间分层"策略：

```rust
impl DiskCache {
    fn evict(&self) {
        // 按最后访问时间排序，优先淘汰旧的
        let mut entries: Vec<_> = self.index.read().unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), v.last_access))
            .collect();

        entries.sort_by(|a, b| a.1.cmp(&b.1));

        while self.current_size.load(Ordering::Acquire) > self.max_size {
            if let Some((key, _)) = entries.pop() {
                self.remove_entry(&key);
            } else {
                break;
            }
        }
    }
}
```

磁盘缓存默认上限 10GB。

## 生成引擎

### 缩略图生成流程

```mermaid
flowchart TD
    A[请求缩略图] --> B{内存缓存命中?}
    B -->|是| C[返回内存缓存]
    B -->|否| D{磁盘缓存命中?}
    D -->|是| E[加载到内存<br/>返回]
    D -->|否| F[生成缩略图]

    F --> G[读取源文件元数据]
    G --> H[解码器：嵌入式缩略图?]
    H -->|有| I[提取嵌入式缩略图]
    H -->|无| J[解码完整图像<br/>降采样到目标尺寸]
    I --> K[缩放到目标尺寸]
    J --> K

    K --> L[编码为 ThumbFormat]
    L --> M[写入内存缓存]
    L --> N[写入磁盘缓存]
    M --> O[返回 Thumbnail]
```

### GeneratorEngine

```rust
pub struct GeneratorEngine {
    format_manager: Arc<FormatManager>,
}

impl GeneratorEngine {
    pub fn generate(
        &self,
        path: &Path,
        size: ThumbSize,
        format: ThumbFormat,
        cancellation: CancellationToken,
    ) -> Result<Thumbnail, ThumbError> {

        // 1. 尝试提取嵌入式缩略图
        let mut reader = std::fs::File::open(path)?;
        // 使用格式探测，读取内嵌的缩略图（RAW/JPEG 通常有）
        if let Some(embedded) = self.try_extract_embedded(&mut reader, size) {
            return Ok(embedded);
        }

        // 2. 尝试快速降采样解码
        let decoder = self.format_manager.create_decoder(&path)?;
        if let Ok(resized) = decoder.decode_resized(size.width.max(size.height)) {
            return self.encode_thumbnail(resized, format);
        }

        // 3. 回退：完整解码 + 缩放
        let full = decoder.decode()?;
        let resized = full.resize(size.width, size.height, Interpolation::Lanczos3);
        self.encode_thumbnail(resized, format)
    }

    fn try_extract_embedded(
        &self,
        reader: &mut dyn Read,
        size: ThumbSize,
    ) -> Option<Thumbnail> {
        // 尝试从 JPEG EXIF / RAW 中提取内嵌缩略图
        // 如果内嵌缩略图尺寸 >= 目标尺寸，直接使用
        // 否则放弃，走完整解码路径
    }
}
```

### 性能优化

生成引擎应用了以下优化：

1. **嵌入式缩略图优先**：JPEG 和 RAW 文件通常内嵌了预览缩略图（如 Canon 的 CR2 包含 JPEG 预览）。提取嵌入式缩略图几乎零成本。
2. **定向降采样**：需要缩略图时，解码器可以设置 `max_dimension` 参数，解码器在解压 JPEG 的哈夫曼编码时直接跳过部分数据块（借助 `libjpeg-turbo` 的 DRI 支持），避免不必要的像素解码。
3. **共享中间结果**：同时请求 SMALL 和 MEDIUM 尺寸时，先生成 MEDIUM 再降采样为 SMALL，避免两次全尺寸解码。

## 异步请求与去重

### 请求去重

当短时间内对同一文件发出多个缩略图请求时（如用户快速滚动文件列表），系统合并请求：

```rust
impl ThumbnailManager {
    pub fn request(
        &self,
        path: &Path,
        size: ThumbSize,
        format: ThumbFormat,
        callback: Box<dyn FnOnce(Result<Thumbnail, ThumbError>) + Send>,
    ) -> RequestHandle {

        let key = self.make_key(path, size, &format);

        // 1. 检查缓存
        if let Some(thumb) = self.check_caches(&key) {
            callback(Ok(thumb));
            return RequestHandle::dummy();
        }

        // 2. 检查是否已有正在生成的任务
        let mut pending = self.pending.write().unwrap();
        if let Some(callbacks) = pending.get_mut(&key) {
            callbacks.push(callback);
            return RequestHandle::joined(key);
        }

        // 3. 创建新任务
        let callbacks = vec![callback];
        pending.insert(key.clone(), callbacks);

        // 4. 提交到任务管理器
        let task = ThumbnailTask {
            key: key.clone(),
            path: path.to_owned(),
            size,
            format,
            manager: self.clone(),
        };

        self.task_mgr.submit(task);
        RequestHandle::new(key)
    }
}
```

当生成任务完成后，一次性回调所有等待的请求：

```rust
impl ThumbnailManager {
    fn on_complete(&self, key: &CacheKey, result: Result<Thumbnail, ThumbError>) {
        let callbacks = self.pending.write().unwrap().remove(key);
        if let Some(callbacks) = callbacks {
            for callback in callbacks {
                callback(result.clone());
            }
        }
    }
}
```

### 优先级

缩略图请求基于可见性分配优先级：

- **可见缩略图**（当前屏幕内的）：优先级 `High`，立即生成。
- **邻近缩略图**（上下各 2 行的）：优先级 `Normal`，提前生成。
- **远处缩略图**（超出邻近区域的）：优先级 `Low`，后台生成。

```rust
impl ThumbnailManager {
    pub fn request_visible(&self, paths: &[PathBuf], size: ThumbSize) {
        for (i, path) in paths.iter().enumerate() {
            let priority = if i < VISIBLE_COUNT {
                TaskPriority::High
            } else if i < VISIBLE_COUNT + PRELOAD_COUNT {
                TaskPriority::Normal
            } else {
                TaskPriority::Low
            };
            self.request_with_priority(path, size, ThumbFormat::RawRgba, priority);
        }
    }
}
```

## 失效策略

### 何时触发失效

```rust
impl ThumbnailManager {
    /// 主动失效（由 FileLibrary 的目录监视触发）
    pub fn invalidate(&self, path: &Path) {
        let sizes = [ThumbSize::SMALL, ThumbSize::MEDIUM, ThumbSize::LARGE, ThumbSize::XLARGE];
        for &size in &sizes {
            let key = CacheKey {
                path: path.to_owned(),
                size,
                format: ThumbFormat::Jpeg { quality: 85 },
                file_modified: SystemTime::UNIX_EPOCH, // 强制失效
                file_size: 0,
            };

            // 从内存缓存移除
            self.mem_cache.write().unwrap().remove(&key);
            // 从磁盘缓存移除
            let _ = self.disk_cache.remove(&key);
        }
    }
}
```

### 被动失效（读取时验证）

每次从缓存读取缩略图时，将缓存条目中记录的源文件修改时间与当前文件系统时间对比。如果不匹配，视为失效，重新生成：

```rust
impl MemCache {
    pub fn get(&mut self, key: &CacheKey) -> Option<Thumbnail> {
        if let Some(entry) = self.cache.get(&key) {
            // 验证源文件是否未修改
            if entry.last_access.elapsed() < Duration::from_secs(5) {
                // 热条目：跳过文件系统检查
                self.hits.fetch_add(1, Ordering::Relaxed);
                return Some(entry.thumbnail.clone());
            }

            // 冷条目：检查文件修改时间
            if let Ok(metadata) = std::fs::metadata(&key.path) {
                if metadata.modified().ok() == Some(key.file_modified)
                    && metadata.len() == key.file_size
                {
                    self.hits.fetch_add(1, Ordering::Relaxed);
                    return Some(entry.thumbnail.clone());
                }
            }
        }

        self.misses.fetch_add(1, Ordering::Relaxed);
        None
    }
}
```

### 批量失效

当目录重命名、移动或批量删除时，使用批量失效避免逐条操作：

```rust
impl ThumbnailManager {
    pub fn invalidate_prefix(&self, prefix: &Path) {
        // 从内存缓存清除所有以 prefix 为前缀的条目
        self.mem_cache.write().unwrap().remove_by_prefix(prefix);
        // 从磁盘缓存清除
        self.disk_cache.remove_by_prefix(prefix);
    }

    pub fn invalidate_all(&self) {
        self.mem_cache.write().unwrap().clear();
        self.disk_cache.clear();
    }
}
```

## 缓存统计

```rust
pub struct CacheStats {
    pub mem_entries: usize,
    pub mem_size: usize,
    pub mem_max: usize,
    pub mem_hits: u64,
    pub mem_misses: u64,
    pub mem_hit_ratio: f64,

    pub disk_entries: usize,
    pub disk_size: u64,
    pub disk_max: u64,
    pub disk_hits: u64,
    pub disk_misses: u64,
    pub disk_hit_ratio: f64,

    pub pending_generations: usize,
    pub active_generations: usize,
    pub avg_generation_time: Duration,
}
```

统计数据通过 `ThumbnailManager::stats()` 获取，可在 TUI 的调试面板中查看。

## 并发安全

`ThumbnailManager` 使用以下策略确保并发安全：

- **`mem_cache`**：`RwLock<MemCache>` 保护，读多写少。
- **`pending`**：`RwLock<HashMap<...>>` 保护，去重合并。
- **`disk_cache`**：内部使用文件锁（`flock` / `LockFileEx`）防止多进程并发写入同一缓存目录。
- **`generator`**：无状态，可安全并发调用。

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| ThumbnailManager | ~400 |
| MemCache（LRU） | ~300 |
| DiskCache（文件系统 + 索引） | ~400 |
| GeneratorEngine | ~350 |
| 嵌入式缩略图提取 | ~200 |
| 请求去重与回调 | ~200 |
| 失效策略 | ~200 |
| 缓存统计 | ~150 |
| 测试 | ~400 |
| **合计** | **~2,600** |

## 性能目标

| 场景 | 目标性能 |
|------|----------|
| 内存缓存命中（L1） | < 0.1 ms |
| 磁盘缓存命中（L2，SSD） | < 5 ms |
| 嵌入式 JPEG 缩略图提取 | < 10 ms |
| RAW 缩略图生成（240px，SSD） | < 200 ms |
| 请求去重合并（同文件 10 次并发请求） | 仅 1 次生成 |
| 内存命中率（典型浏览会话） | > 85% |
| 总命中率（L1 + L2，典型会话） | > 95% |
| 单次滚动（30 个新缩略图请求）总耗时 | < 1.5 s |
