# 日志系统

imgcore 使用 [tracing](https://github.com/tokio-rs/tracing) 生态系统实现结构化、可观测的日志体系。后端和前端统一日志策略，确保开发调试和生产故障排查的体验一致。

## 架构总览

```mermaid
flowchart TB
    subgraph Rust[Rust 后端]
        TR["tracing crate<br/>(宏: info!, warn!, error!, debug!, trace!)"]
        TS["tracing-subscriber<br/>(日志处理框架)"]
        TA["tracing-appender<br/>(滚动文件输出)"]
        EF["EnvFilter<br/>(动态级别控制)"]
        JS["JSON 格式化器<br/>(结构化输出)"]
        TR --> TS
        TS --> EF
        TS --> JS
        TS --> TA
    end
    subgraph Frontend[前端]
        Logger["logger.ts<br/>(Logger 类)"]
        Console["console.*<br/>(开发环境)"]
        TauriInvoke["invoke('log_event')<br/>(生产环境)"]
        Logger --> Console
        Logger --> TauriInvoke
    end
    subgraph Output[日志输出]
        StdOut["标准输出<br/>(终端)"]
        File["logs/imgcore.*.log<br/>(JSON 滚动文件)"]
        WebView["Tauri WebView 控制台"]
    end

    TS --> StdOut
    TA --> File
    TauriInvoke -->|Tauri 命令| TR
    Console --> WebView
```

### 核心设计原则

1. **结构化的**：所有日志以结构化字段（键值对）形式记录，便于机器解析和搜索。
2. **分层级的**：trace / debug / info / warn / error 五级，通过 EnvFilter 动态控制。
3. **统一化的**：前端和后端的日志最终汇聚到同一管道（生产环境通过 Tauri 桥接）。
4. **低开销的**：在 release 构建中，未启用的日志级别在编译时被消除。

## tracing 生态系统

### 核心 crate

| crate | 版本 | 角色 |
|-------|------|------|
| `tracing` | 0.1 | 核心 API：宏 (`info!`, `debug!` 等) 和 `Span` / `Event` |
| `tracing-subscriber` | 0.3 | 日志处理框架：`EnvFilter`、`fmt` 格式化器、JSON 输出 |
| `tracing-appender` | 0.2 | 非阻塞文件 appender，支持按时间滚动 |

### 宏的使用规范

在 Rust 代码中，使用以下宏记录日志：

```rust
// 基础用法
use tracing::{info, warn, error, debug, trace};

// info! — 记录重要事件（默认级别）
info!("文件加载完成", file_id = %file_id, size = %file_size);

// warn! — 异常但可恢复的情况
warn!("缩略图缓存未命中，重新生成", thumb_id = %thumb_id);

// error! — 错误事件（包含错误字段）
error!("DAG 执行失败", pipeline_id = %pipeline_id, error = %err);

// debug! — 开发调试信息（默认不输出）
debug!("缓存命中", cache_key = %key, latency_ms = latency);

// trace! — 极详细信息（默认不输出）
trace!("节点调度", node_id = node.id, deps = ?node.dependencies);
```

### 结构化日志 vs 字符串拼接

**正确做法**：使用结构化字段

```rust
// 推荐：结构化字段
info!("照片已处理", file_id = %id, elapsed_ms = elapsed);

// 不推荐：字符串拼接
info!("照片已处理: {} 耗时 {}ms", id, elapsed);
```

结构化日志的优势：

1. **可搜索性**：可以直接按 `file_id` 字段过滤日志。
2. **可聚合性**：可以统计所有 `elapsed_ms > 1000` 的事件。
3. **机器友好**：JSON 输出时每个字段都是独立的值，而非嵌入在字符串中。

### Span 使用

`tracing::Span` 用于跨多个事件的上下文传递：

```rust
use tracing::{span, info_span, instrument};

// 方式一：手动创建 span
let span = info_span!("batch_process", batch_id = %batch_id);
let _guard = span.enter();
info!("开始批量处理");
// ... span 范围内的所有日志都会自动携带 batch_id 字段

// 方式二：使用 #[instrument] 属性
#[instrument(skip(self))]
pub async fn process_file(&self, file_id: &str) -> Result<(), Error> {
    // 函数入口自动创建 span，包含 file_id 参数
    info!("开始处理文件");
    // 函数返回时自动关闭 span
    Ok(())
}
```

## 日志初始化

日志系统在 `crates/imgcore-tui/src/logging.rs` 中初始化：

```rust
use tracing_subscriber::EnvFilter;
use tracing_appender::rolling;

pub fn init_logging(env: &str) -> Result<(), Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("imgcore=info,warn"));

    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true);

    match env {
        "dev" => {
            let file_appender = rolling::daily("logs", "imgcore.log");
            subscriber
                .with_writer(file_appender)
                .json()
                .init();
        }
        "production" => {
            let file_appender = rolling::daily("logs", "imgcore.log");
            subscriber
                .with_writer(file_appender)
                .json()
                .init();
        }
        _ => {
            subscriber.init();
        }
    }

    tracing::info!("Logging initialized (env: {})", env);
    Ok(())
}
```

### 初始化流程

```mermaid
flowchart TD
    A["程序启动"] --> B["logging::init_logging(env)"]
    B --> C{"env 参数"}
    C -->|"dev"| D["EnvFilter<br/>imgcore=info,warn"]
    C -->|"production"| D
    C -->|其他| E["EnvFilter<br/>imgcore=info,warn"]
    D --> F["JSON 格式化器"]
    D --> G["tracing-appender<br/>daily rolling: logs/imgcore.log"]
    F --> H["输出：滚动 JSON 文件"]
    E --> I["默认格式化器"]
    I --> J["输出：终端"]
    H --> K["初始化完成"]
    J --> K
```

### env 参数决策矩阵

| env 值  | 终端输出 | 文件输出 | 文件格式 | 使用场景 |
|---------|---------|---------|---------|---------|
| `"dev"` | 否 | 是 (`logs/imgcore.log`) | JSON | 开发环境，通过 `tail -f` 查看 |
| `"production"` | 否 | 是 (`logs/imgcore.log`) | JSON | 生产环境，统一日志采集 |
| 其他 | 是 | 否 | 纯文本 | 快速调试，临时运行 |

> **注意**：开发环境（`env = "dev"`）中，终端输出来自 `cargo watch` 的标准输出和 `panic!` 信息，而 JSON 日志由 `tracing-appender` 异步写入文件。这意味着开发者在终端看到的是 Rust 的编译信息和 panic 的默认输出，而非 tracing 的日志——tracing 日志在 `logs/` 目录中。

## 环境变量控制

### RUST_LOG

通过 `RUST_LOG` 环境变量在运行时控制日志级别：

```bash
# 基本用法
RUST_LOG=imgcore=debug cargo run -p imgcore-tui

# 多个 crate 不同级别
RUST_LOG=imgcore_dag=trace,imgcore_io=info cargo run -p imgcore-tui

# 全局设置（非常详细）
RUST_LOG=debug cargo run -p imgcore-tui
```

级别语法：`<target>=<level>[,<target>=<level>...]`

- `target` 通常是 crate 名或模块路径（如 `imgcore_dag::executor`）
- `level` 可以是 `trace`、`debug`、`info`、`warn`、`error` 或 `off`

### 默认过滤器

如果未设置 `RUST_LOG`，默认使用：

```
imgcore=info,warn
```

这意味着：
- `imgcore` 前缀的 target 输出 `info` 及以上级别的日志。
- 其他 target 输出 `warn` 及以上级别的日志（防止第三方 crate 的调试信息污染输出）。

### 日志级别参考

| 级别 | 使用场景 | 在代码中的频率 | 默认是否输出 |
|------|---------|---------------|-------------|
| `ERROR` | 不可恢复的错误、系统故障 | 少 | 是 |
| `WARN` | 可恢复的异常、降级行为 | 中等 | 是 |
| `INFO` | 重要生命周期事件 | 中等 | 是 |
| `DEBUG` | 开发调试信息 | 多 | 否 |
| `TRACE` | 极细粒度追踪（如循环每次迭代） | 很多 | 否 |

## JSON 日志格式

开发和生产环境中的 JSON 日志格式示例：

```json
{
  "timestamp": "2026-07-19T10:30:00.123456Z",
  "level": "INFO",
  "fields": {
    "message": "DAG execution complete",
    "pipeline_id": "p-abc-123",
    "elapsed_ms": 245,
    "node_count": 8
  },
  "target": "imgcore_dag::executor",
  "thread_id": "ThreadId(3)",
  "file": "crates/imgcore-dag/src/executor.rs",
  "line": 127,
  "spans": [
    { "name": "process_file", "fields": { "file_id": "f-xyz-789" } }
  ]
}
```

### 字段说明

| 字段 | 类型 | 说明 | 始终存在 |
|------|------|------|---------|
| `timestamp` | ISO 8601 | 事件发生时间 | 是 |
| `level` | string | 日志级别 | 是 |
| `fields.message` | string | 日志消息 | 是 |
| `fields.*` | 任意 | 结构化字段 | 否 |
| `target` | string | 代码模块路径 | 是 |
| `thread_id` | string | 线程标识 | 是 (`with_thread_ids(true)`) |
| `file` | string | 源文件路径 | 是 (`with_file(true)`) |
| `line` | number | 行号 | 是 (`with_line_number(true)`) |
| `spans` | array | 当前 span 栈 | 否 |

## 前端日志

前端日志系统位于 `frontend/src/utils/logger.ts`：

```typescript
type LogLevel = 'DEBUG' | 'INFO' | 'WARN' | 'ERROR';

class Logger {
  private prefix = '[imgcore]';

  async log(level: LogLevel, message: string, meta?: Record<string, unknown>) {
    if (import.meta.env.DEV) {
      const fn = level === 'ERROR' ? console.error
        : level === 'WARN' ? console.warn
        : level === 'INFO' ? console.info
        : console.debug;
      fn(`${this.prefix} ${message}`, meta ?? '');
      return;
    }
    // 生产模式通过 Tauri invoke
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      invoke('log_event', { level, message, meta: meta ?? {} });
    } catch {
      // 静默失败
    }
  }

  debug(msg: string, meta?: Record<string, unknown>) { this.log('DEBUG', msg, meta); }
  info(msg: string, meta?: Record<string, unknown>) { this.log('INFO', msg, meta); }
  warn(msg: string, meta?: Record<string, unknown>) { this.log('WARN', msg, meta); }
  error(msg: string, meta?: Record<string, unknown>) { this.log('ERROR', msg, meta); }
}

export const logger = new Logger();
```

### 双模式设计

```mermaid
flowchart LR
    subgraph Dev[开发环境<br/>import.meta.env.DEV = true]
        L1["logger.info('msg', {key: val})"]
        L1 --> C["console.info('[imgcore] msg', {key: val})"]
        C --> BW["浏览器 DevTools 控制台"]
    end
    subgraph Prod[生产环境<br/>import.meta.env.DEV = false]
        L2["logger.info('msg', {key: val})"]
        L2 --> INV["invoke('log_event', ...)"]
        INV --> T["Tauri 命令"]
        T --> RS["tracing::info!('msg', ...)"]
        RS --> JSON["JSON 日志文件"]
    end
```

### 使用示例

```typescript
import { logger } from '../utils/logger';

// 记录信息事件
logger.info('文件列表已加载', {
  count: files.length,
  source: 'local',
});

// 记录警告
logger.warn('缩略图生成超时，使用降级显示', {
  fileId: currentFile.id,
  timeoutMs: 5000,
});

// 记录错误
try {
  await processPipeline();
} catch (err) {
  logger.error('管道处理失败', {
    pipelineId: pipelineId,
    error: err instanceof Error ? err.message : String(err),
  });
}
```

### 静默失败策略

生产环境中，如果 Tauri bridge 不可用（如运行在纯浏览器环境而非 Tauri 窗口），`invoke` 调用会静默失败。这确保：

1. 前端逻辑不受日志系统影响。
2. 在无 Tauri 的测试环境中不会产生日志错误。
3. 开发环境（Vite + 浏览器）始终使用 console 输出。

## Tauri 日志桥接

生产环境中，前端通过 Tauri 命令将日志发送到 Rust 后端：

```rust
// 在 imgcore-tui 的 commands.rs 中
#[tauri::command]
fn log_event(level: String, message: String, meta: Option<serde_json::Value>) {
    let meta = meta.unwrap_or(serde_json::Value::Null);
    match level.to_uppercase().as_str() {
        "ERROR" => tracing::error!(target: "frontend", message, ?meta),
        "WARN"  => tracing::warn!(target: "frontend", message, ?meta),
        "INFO"  => tracing::info!(target: "frontend", message, ?meta),
        "DEBUG" => tracing::debug!(target: "frontend", message, ?meta),
        _       => tracing::trace!(target: "frontend", message, ?meta),
    }
}
```

这样，前端日志和 Rust 后端日志共享相同的管道：

| 归属 | 输出目标 | 格式 |
|------|---------|------|
| Rust 后端日志 | JSON 文件 | tracing JSON |
| 前端日志（开发） | 浏览器控制台 | 纯文本 |
| 前端日志（生产） | JSON 文件（通过 Tauri） | tracing JSON |
| 前端日志（测试） | 静默丢弃 | N/A |

## 日志文件管理

### 滚动策略

使用 `tracing-appender` 的 `rolling::daily("logs", "imgcore.log")`：

- **目录**：项目根目录的 `logs/`（相对于工作目录）。
- **文件名**：`imgcore.YYYY-MM-DD.log`（如 `imgcore.2026-07-19.log`）。
- **滚动**：每日 00:00 自动创建新文件，旧文件保留在 `logs/` 目录中。
- **清理**：日志不会自动删除。建议部署定期清理任务（如 `logrotate`）或 CI 步骤自动归档。

### 日志文件分析

JSON 格式的日志文件可直接用标准工具分析：

```bash
# 查看最新日志
tail -f logs/imgcore.2026-07-19.log | jq '.'
tail -f logs/imgcore.2026-07-19.log | jq 'select(.level == "ERROR")'

# 统计各级别日志数量
cat logs/imgcore.2026-07-19.log | jq -r '.level' | sort | uniq -c

# 按模块筛选
cat logs/imgcore.2026-07-19.log | jq 'select(.target | startswith("imgcore_dag"))'

# 查找耗时超过阈值的事件
cat logs/imgcore.2026-07-19.log | jq 'select(.fields.elapsed_ms > 1000)'

# 实时监控错误
tail -f logs/imgcore.2026-07-19.log | jq -c 'select(.level == "ERROR")'
```

## 在 E2E 测试中使用日志

E2E 测试的 Watchdog 系统包含 `LogKeywordMonitor`，用于监视日志中的错误关键词：

```typescript
// frontend/e2e/watchdog/LogKeywordMonitor.ts
export class LogKeywordMonitor implements Watchdog {
  private keywords = ['panic', 'ERROR', 'FATAL', 'unreachable', 'OOM'];
  
  async monitor(page: Page): Promise<WatchdogResult> {
    const logs = await page.evaluate(() => {
      // 从浏览器控制台收集日志
      return (window as any).__e2e_logs || [];
    });
    
    for (const log of logs) {
      for (const keyword of this.keywords) {
        if (log.includes(keyword)) {
          return { status: 'FAIL', message: `检测到关键词: ${keyword}`, evidence: log };
        }
      }
    }
    return { status: 'PASS' };
  }
}
```

这意味着 E2E 测试天然会捕获因日志记录不当导致的意外输出（如不应该打印到控制台的敏感信息）。

## 添加日志的最佳实践

### DO

```rust
// 使用结构化字段
info!("管道执行", pipeline_id = %id, elapsed = %elapsed, status = "completed");

// 在 span 上下文中记录
#[instrument(skip(data))]
fn process(data: &[u8]) {
    info!("开始处理", data_len = data.len());
}

// 错误日志包含错误类型
error!("加载失败", path = %path, error = %err);
```

### DON'T

```rust
// 不要使用字符串拼接
info!("管道 {} 执行完毕，耗时 {}", id, elapsed);

// 不要记录敏感信息
info!("用户密码", password = %password); // 禁止！

// 不要在热点循环中使用 trace!（除非你有充分理由）
for item in huge_list {
    trace!("处理项目", item = %item); // 高频日志使用 debug! 或更低
}

// 不要吞掉错误后不记录
if let Err(e) = do_something() {
    // 什么都没做——错误被静默丢弃
}
```

### 日志级别选择指南

| 情景 | 级别 | 示例消息 |
|------|------|---------|
| 程序启动/关闭 | `info!` | "服务器启动完成" |
| 用户操作 | `info!` | "打开文件: /path/to/photo.raw" |
| 功能使用 | `info!` | "应用插件: 色阶调整" |
| 预期内的边界情况 | `warn!` | "缓存未命中，回退到磁盘读取" |
| 外部服务异常 | `warn!` | "Tauri IPC 超时，重试中" |
| 不可恢复的故障 | `error!` | "磁盘写入失败，文件可能已损坏" |
| 内部状态变化 | `debug!` | "DAG 节点状态: running → completed" |
| 性能指标 | `debug!` | "缩略图生成延迟: 45ms" |
| 算法细节 | `trace!` | "插值采样: x=12.3, y=45.6, 权重=0.78" |
| 第三方库调用 | `trace!` | "LCMS2 转换完成，输出色彩空间: sRGB" |

## 故障排查

### 日志不输出

检查以下几点：

1. **EnvFilter 配置**：确认 `RUST_LOG` 设置正确。`RUST_LOG=imgcore=debug` 开启 debug，`RUST_LOG=off` 完全关闭。
2. **日志文件位置**：默认 `logs/` 目录相对于程序工作目录。Tauri 应用的工作目录可能与项目根目录不同。
3. **JSON 文件存在**：检查 `logs/imgcore.*.log` 文件是否存在且非空。
4. **前端日志模式**：确认 `import.meta.env.DEV` 的值。如果预期是开发环境但日志不输出到 console，检查构建模式。

### 日志文件大小增长过快

1. 检查是否有 `trace!` 或 `debug!` 在热点路径中。
2. 调整 `EnvFilter` 在生产环境中使用更高级别：`imgcore=warn`。
3. 部署 `logrotate` 配置自动切割和压缩。

## 下一步

- [脚本体系](./scripts) — 了解 `log.sh` 与 tracing 日志系统的关系
- [开发工作流](./workflow) — 使用日志进行调试的技巧
- [代码规范](./conventions) — 日志相关的代码审查标准
