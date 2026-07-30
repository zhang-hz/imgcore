# imgcore-tasks：队列、并行执行、进度与取消

## 概述

`imgcore-tasks` 是 PhotoPipeline 的异步任务调度系统，负责管理工作线程池、任务队列、执行调度、进度报告和取消机制。在图像处理管线中，许多操作（RAW 解码、大图导出、缩略图生成、批量处理等）可能需要数百毫秒甚至数秒完成，这些操作需要被异步调度以避免阻塞 UI 响应。

与简单的 `thread::spawn` 或 `rayon` 并行迭代器不同，`imgcore-tasks` 提供了完整的任务生命周期管理——从提交、排队、调度执行、进度跟踪到取消和错误处理——以及与 TUI 层的事件集成。

## 整体架构

```mermaid
flowchart TD
    subgraph "imgcore-tasks"
        TM[TaskManager]
        TQ[TaskQueue]
        TP[ThreadPool]
        PR[Progress Reporter]
        CL[Cancellation Manager]
    end

    subgraph "任务生命周期"
        SUB[提交] --> QUE[排队]
        QUE --> SCH[调度]
        SCH --> EXEC[执行]
        EXEC --> COMP[完成/失败/取消]
        COMP --> CALL[回调通知]
    end

    subgraph "外部模块"
        DAG[imgcore-dag<br/>DAG 引擎]
        IO[imgcore-io<br/>编解码]
        THUMB[imgcore-thumb<br/>缩略图]
        TUI[imgcore-tui<br/>终端界面]
    end

    DAG -->|execute_subgraph| TM
    IO -->|decode_file| TM
    THUMB -->|generate_thumb| TM
    TUI -->|progress bar| PR
    TUI -->|cancel button| CL

    TM --> TQ
    TM --> TP
    TP --> PR
    TP --> CL
```

## Task 定义

所有可调度的任务都实现 `Task` trait：

```rust
#[async_trait]
pub trait Task: Send + 'static {
    /// 任务类型名称（用于调试和指标）
    fn name(&self) -> &'static str;

    /// 任务优先级
    fn priority(&self) -> TaskPriority {
        TaskPriority::Normal
    }

    /// 执行任务
    async fn run(&mut self, ctx: TaskContext) -> TaskResult<Box<dyn Any + Send>>;

    /// 可选的进度回调（覆盖默认进度报告）
    fn progress_callback(&self) -> Option<ProgressCallback> {
        None
    }
}
```

### TaskContext

运行时上下文传递给正在执行的任务：

```rust
pub struct TaskContext {
    /// 任务 ID
    pub task_id: TaskId,
    /// 进度报告器
    pub progress: ProgressHandle,
    /// 取消令牌
    pub cancellation: CancellationToken,
    /// 共享资源管理器
    pub resources: Arc<ResourceManager>,
    /// 任务开始时间
    pub started_at: Instant,
}
```

### 任务标识与元数据

```rust
pub struct TaskInfo {
    pub id: TaskId,
    pub name: &'static str,
    pub priority: TaskPriority,
    pub status: TaskStatus,
    pub progress: f32,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration: Option<Duration>,
    pub error: Option<String>,
    pub subtasks: Vec<TaskId>,
}

pub enum TaskStatus {
    Pending,       // 队列中等待
    Queued,        // 已分配到线程池
    Running,       // 正在执行
    Completed,     // 成功完成
    Failed,        // 执行失败
    Cancelled,     // 被取消
}
```

## TaskManager

`TaskManager` 是任务系统的入口点：

```rust
pub struct TaskManager {
    /// 任务队列
    queue: Arc<TaskQueue>,
    /// 线程池
    pool: Arc<ThreadPool>,
    /// 已完成任务的结果缓存
    results: Arc<RwLock<HashMap<TaskId, TaskResult<Box<dyn Any + Send>>>>>,
    /// 任务状态变更事件的发送器
    event_sender: broadcast::Sender<TaskEvent>,
    /// 活跃任务计数
    active_count: AtomicUsize,
}

impl TaskManager {
    /// 创建 TaskManager，指定线程池大小
    pub fn new(num_workers: usize) -> Self;

    /// 提交任务并返回任务句柄
    pub fn submit<T: Task + 'static>(&self, task: T) -> TaskHandle;

    /// 提交一组任务并等待所有完成
    pub fn submit_all<T: Task + 'static>(&self, tasks: Vec<T>) -> Vec<TaskHandle>;

    /// 根据 ID 取消任务
    pub fn cancel(&self, task_id: TaskId) -> Result<(), TaskError>;

    /// 取消所有匹配条件的任务
    pub fn cancel_by(&self, predicate: Box<dyn Fn(&TaskInfo) -> bool + Send>);

    /// 获取当前状态快照
    pub fn snapshot(&self) -> TaskSnapshot;

    /// 监听任务事件
    pub fn events(&self) -> broadcast::Receiver<TaskEvent>;

    /// 等待所有任务完成
    pub async fn wait_for_idle(&self) {
        while self.active_count.load(Ordering::Acquire) > 0 {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}
```

### 创建与配置

```rust
let task_mgr = TaskManager::new(
    AppConfig::load().performance.max_threads.max(2)
);
```

默认线程数 = `min(num_cpus::get(), 16)`。用户可以在设置中覆盖。

## 任务队列

### 优先级队列

```rust
pub enum TaskPriority {
    Low = 0,         // 后台任务（如预生成缩略图）
    Normal = 1,      // 默认优先级
    High = 2,        // 用户交互（如预览更新）
    Critical = 3,    // 阻止 UI 响应的任务（如打开文件）
}
```

队列使用优先级堆（`BinaryHeap` 包装），高优先级任务始终先于低优先级任务弹出：

```rust
pub struct TaskQueue {
    queue: Mutex<BinaryHeap<PendingTask>>,
}

impl TaskQueue {
    pub fn push(&self, task: PendingTask) {
        self.queue.lock().unwrap().push(task);
    }

    pub fn pop(&self) -> Option<PendingTask> {
        self.queue.lock().unwrap().pop()
    }
}

// BinaryHeap 要求 Ord，按优先级 + 提交时间排序
struct PendingTask {
    priority: TaskPriority,
    submitted_at: Instant,
    task: Box<dyn Task>,
}

impl Ord for PendingTask {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority.cmp(&other.priority)
            .then_with(|| other.submitted_at.cmp(&self.submitted_at))
    }
}
```

### 队列限制

- 最大队列深度：10,000 个任务（超过则拒绝新提交）。
- 按优先级的水位线：低优先级任务超过 5,000 个时自动丢弃最旧的。
- 去重：具有相同 `name` 和输入参数的任务可以被去重（适用于缩略图批量生成）。

## 线程池

### Worker 实现

```rust
pub struct ThreadPool {
    workers: Vec<Worker>,
    queue: Arc<TaskQueue>,
    shutdown: AtomicBool,
}

struct Worker {
    thread: Option<JoinHandle<()>>,
    index: usize,
}

impl Worker {
    fn spawn(index: usize, queue: Arc<TaskQueue>, shutdown: Arc<AtomicBool>) -> Self {
        let thread = std::thread::spawn(move || {
            while !shutdown.load(Ordering::Acquire) {
                match queue.pop() {
                    Some(pending) => {
                        // 执行任务
                        let runtime = tokio::runtime::Handle::current();
                        runtime.block_on(pending.task.run(TaskContext::new()));
                    }
                    None => {
                        // 空闲等待（带让步）
                        std::thread::yield_now();
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
            }
        });

        Self { thread: Some(thread), index }
    }
}
```

每个 Worker 运行在自己的 OS 线程中，使用 `tokio::runtime::Handle` 驱动异步任务执行。这与 `imgcore-tui` 的异步运行时共享同一个 tokio 实例，避免了多运行时的开销。

### 动态调整

线程池大小可以根据系统负载动态调整：

```rust
impl TaskManager {
    pub fn resize_pool(&self, new_size: usize) {
        let current = self.pool.size();
        if new_size > current {
            self.pool.add_workers(new_size - current);
        } else if new_size < current {
            self.pool.remove_workers(current - new_size);
        }
        // 通知配置系统
        log::info!("Thread pool resized: {} -> {}", current, new_size);
    }
}
```

## 进度报告

### ProgressHandle

```rust
pub struct ProgressHandle {
    sender: crossbeam_channel::Sender<ProgressUpdate>,
}

impl ProgressHandle {
    /// 设置进度（0.0 - 1.0）
    pub fn set_progress(&self, value: f32);

    /// 设置进度并携带消息
    pub fn set_progress_with_message(&self, value: f32, message: &str);

    /// 设置子任务进度（用于嵌套任务）
    pub fn set_subtask_progress(&self, subtask: &str, value: f32);

    /// 标记完成
    pub fn complete(&self);

    /// 标记失败
    pub fn fail(&self, error: String);
}
```

### 进度报告架构

```mermaid
flowchart LR
    subgraph "Worker Thread"
        T[Task 执行]
        P[ProgressHandle]
    end

    subgraph "报告通道"
        CH[crossbeam_channel<br/>无锁 MPMC]
    end

    subgraph "UI 线程"
        PR[ProgressReporter]
        TUI[imgcore-tui<br/>进度条]
    end

    T -->|set_progress| P
    P -->|发送| CH
    CH -->|接收| PR
    PR -->|聚合去抖| TUI
```

跨通道使用 `crossbeam_channel` 的无锁 MPMC（多生产者多消费者）队列，避免在高频进度更新时对 UI 线程产生压力。UI 端以约 33ms（30fps）的间隔轮询进度更新，去抖过度频繁的进度消息。

### 聚合示例

```rust
pub struct ProgressAggregator {
    tasks: HashMap<TaskId, f32>,
    last_emitted: Instant,
    debounce: Duration,
}

impl ProgressAggregator {
    pub fn update(&mut self, id: TaskId, progress: f32) {
        self.tasks.insert(id, progress);
        if self.last_emitted.elapsed() >= self.debounce {
            self.emit();
            self.last_emitted = Instant::now();
        }
    }

    fn emit(&self) {
        let overall = self.tasks.values().sum::<f32>() / self.tasks.len() as f32;
        // 通过事件系统发送聚合进度
    }
}
```

## 取消机制

### CancellationToken

取消使用令牌模式（token pattern），这是 Rust 异步生态的标准做法：

```rust
#[derive(Clone)]
pub struct CancellationToken {
    inner: Arc<AtomicBool>,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self { inner: Arc::new(AtomicBool::new(false)) }
    }

    /// 发起取消请求
    pub fn cancel(&self) {
        self.inner.store(true, Ordering::Release);
    }

    /// 检查是否被取消
    pub fn is_cancelled(&self) -> bool {
        self.inner.load(Ordering::Acquire)
    }

    /// 异步等待取消
    pub async fn cancelled(&self) {
        while !self.is_cancelled() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}
```

### 在任务中使用

```rust
impl Task for ExportTask {
    async fn run(&mut self, ctx: TaskContext) -> TaskResult<Box<dyn Any + Send>> {
        for (i, chunk) in self.chunks.iter().enumerate() {
            if ctx.cancellation.is_cancelled() {
                return Err(TaskError::Cancelled);
            }

            process_chunk(chunk)?;

            ctx.progress.set_progress(i as f32 / self.chunks.len() as f32);

            // 在长时间操作中定期检查
            if i % 10 == 0 {
                tokio::yield_now().await;
            }
        }
        Ok(Box::new(()))
    }
}
```

### 取消传播

当一个任务被取消时，其所有子任务也会被递归取消：

```rust
impl TaskManager {
    fn cancel_recursive(&self, task_id: TaskId) {
        if let Some(info) = self.task_info(task_id) {
            self.cancel_tokens.write().unwrap().get(&task_id)
                .map(|token| token.cancel());

            for subtask_id in &info.subtasks {
                self.cancel_recursive(*subtask_id);
            }
        }
    }
}
```

## 事件系统

任务状态变更通过广播通道通知监听者：

```rust
#[derive(Debug, Clone)]
pub enum TaskEvent {
    Submitted {
        task_id: TaskId,
        name: &'static str,
        priority: TaskPriority,
    },
    Started {
        task_id: TaskId,
        worker_index: usize,
    },
    Progress {
        task_id: TaskId,
        progress: f32,
        message: Option<String>,
    },
    Completed {
        task_id: TaskId,
        duration: Duration,
    },
    Failed {
        task_id: TaskId,
        error: String,
        duration: Duration,
    },
    Cancelled {
        task_id: TaskId,
    },
    BatchProgress {
        /// 活跃任务总数
        active: usize,
        /// 队列积压
        queued: usize,
        /// 整体进度
        overall_progress: f32,
    },
}
```

## DAG 引擎集成

`imgcore-dag` 使用 `imgcore-tasks` 调度节点的并行执行：

```rust
impl DAGExecutor {
    async fn execute_node_async(&self, node: NodeId, task_mgr: &TaskManager) -> Result<(), ExecError> {
        let node_task = NodeExecutionTask::new(node, self.graph.clone());
        let handle = task_mgr.submit(node_task);
        let result = handle.await;

        // 如果任务被取消，传播到 DAG 执行
        if matches!(&result, Err(TaskError::Cancelled)) {
            return Err(ExecError::Cancelled);
        }

        result.map(|_| ())
    }

    async fn execute_graph_async(&mut self) -> Result<ExecutionResult, ExecError> {
        let sorted = self.graph.topological_sort()?;
        let task_mgr = self.task_mgr.clone();
        let mut handles = Vec::new();

        // 按层级并行提交
        for level in self.level_order(&sorted) {
            for node in level {
                if self.should_execute(node) {
                    let handle = self.execute_node_async(node, &task_mgr).await?;
                    handles.push(handle);
                }
            }
        }

        // 等待所有完成
        for handle in handles {
            handle.await?;
        }

        Ok(ExecutionResult::success())
    }
}
```

## 使用示例

### 基本提交

```rust
let task_mgr = TaskManager::new(4);

// 提交"解码 RAW"任务
let handle = task_mgr.submit(DecodeTask {
    path: "/photos/cr2/IMG_0001.CR2".into(),
    params: Default::default(),
});

// 监听进度
let mut events = task_mgr.events();
tokio::spawn(async move {
    while let Ok(event) = events.recv().await {
        match event {
            TaskEvent::Progress { task_id, progress, .. } => {
                println!("Task {}: {:.1}%", task_id, progress * 100.0);
            }
            TaskEvent::Completed { task_id, duration } => {
                println!("Task {} completed in {:?}", task_id, duration);
            }
            _ => {}
        }
    }
});

// 等待结果
let result = handle.await;
```

### 批量提交

```rust
let tasks: Vec<_> = files.into_iter()
    .map(|f| ThumbnailTask { path: f.path, size: 320 })
    .collect();

let handles = task_mgr.submit_all(tasks);

// 等待所有缩略图生成完成
let results = futures::future::join_all(handles).await;
```

## 指标与监控

`TaskManager` 内部维护了一组原子计数器：

```rust
pub struct TaskMetrics {
    pub total_submitted: AtomicU64,
    pub total_completed: AtomicU64,
    pub total_failed: AtomicU64,
    pub total_cancelled: AtomicU64,
    pub total_time_spent: AtomicU64,  // 微秒
    pub peak_queued: AtomicUsize,
    pub peak_active: AtomicUsize,
}
```

这些指标可以通过 TUI 的调试面板查看，有助于诊断性能瓶颈。

## 代码规模估算

| 组件 | 预计行数 |
|------|----------|
| Task / TaskInfo 定义 | ~200 |
| TaskManager | ~350 |
| TaskQueue（优先级堆） | ~200 |
| ThreadPool + Worker | ~350 |
| ProgressHandle + 聚合器 | ~250 |
| CancellationToken | ~150 |
| 事件系统 | ~150 |
| DAG 集成 | ~200 |
| 指标与监控 | ~150 |
| 测试 | ~400 |
| **合计** | **~2,400** |

## 性能目标

| 场景 | 目标性能 |
|------|----------|
| 任务提交延迟（高负载） | < 10 μs |
| 任务调度延迟（高优先级，空闲池） | < 50 μs |
| 进度更新处理吞吐 | > 100,000 更新/秒 |
| 取消传播延迟 | < 1 ms |
| 线程池动态调整 | < 100 μs |
| 批量 100 个轻量任务完成时间（8 核） | < 200 ms |
