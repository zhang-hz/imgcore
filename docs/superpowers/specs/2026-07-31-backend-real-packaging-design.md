# imgcore 后端真实化 + 完整软件包 + E2E 基础设施 — 设计规格

> **版本**: 1.0
> **状态**: 已批准（设计呈现五节全部确认）
> **最后更新**: 2026-07-31
> **基于**: GUI V2 集成交付设计 (2026-07-29) + 6 个 Cycle 交付物 + 无降级目标基线
> **技术栈**: Tauri v2 + React 19 + TypeScript strict + Vitest 4 + Playwright + tauri-driver
> **核心原则**: 后端零 mock 零桩、全链路无功能降级、第三方库无降级、真实构建软件包、E2E 基于完整包运行、路径指纹全命中验证（AND）

---

## 目录

1. [背景与目标](#1-背景与目标)
2. [无降级目标基线](#2-无降级目标基线)
3. [现状盘点与缺口清单](#3-现状盘点与缺口清单)
4. [总体架构](#4-总体架构)
5. [任务 T1：codec 全量注册](#5-任务-t1codec-全量注册)
6. [任务 T2：图恢复 + pipeline/preview 真实执行](#6-任务-t2图恢复--pipelinepreview-真实执行)
7. [任务 T3：前后端双日志 + 路径指纹基础](#7-任务-t3前后端双日志--路径指纹基础)
8. [任务 T4：batch 全链路真实化](#8-任务-t4batch-全链路真实化)
9. [任务 T5：小型补全](#9-任务-t5小型补全)
10. [任务 T6：zip 完整软件包](#10-任务-t6zip-完整软件包)
11. [任务 T7：E2E 测试基础设施](#11-任务-t7e2e-测试基础设施)
12. [任务 T8：回归验证 + 文档](#12-任务-t8回归验证--文档)
13. [路径指纹验证清单](#13-路径指纹验证清单)
14. [错误处理总表](#14-错误处理总表)
15. [验收标准](#15-验收标准)
16. [工作量估算](#16-工作量估算)

---

## 1. 背景与目标

imgcore 已通过 6 个 Cycle 完成 GUI V2 的 UI 打磨、文档与构建基础。但后端存在系统性 mock/stub：批处理与管线执行引擎未真实化、codec 注册表为空、日志不可追溯、无真实安装包。本规格的目标：

| # | 目标 | 验收判据 |
|---|------|---------|
| A1 | 后端真实可用，全链路无功能降级 | 路径指纹 CP1-12 × FP1-6 全部命中（AND） |
| A2 | 第三方库无降级 | 6 类 codec 全量注册并真实调用（日志含库名证据） |
| A3 | 高精度设计目标无降级 | 端到端 32 位浮点域处理，无 8-bit 中间降级路径 |
| A4 | 真实构建完整软件包（zip） | `release/imgcore-<version>-linux-x64.zip` 可解压运行 |
| A5 | E2E 基于完整软件包运行 | 全部 spec 从 zip 解压目录启动，窗口可见 |
| A6 | E2E 测试基础设施：可维护/可扩展/任意序列/实时异常检测 | 见第 11 节架构规格 |

## 2. 无降级目标基线

验收判据按四层组织，任何一层不达标即视为降级。

### 层 1：原始设计目标（2026-07-29 spec 第 3-9 章）

| # | 目标 | 来源 | 当前状态 |
|---|------|------|---------|
| G1 | 全流程真实可用：Library 选片 → Develop 真实调参 → Batch 真实导出 | Cycle 1-4 验收标准 | 缺口（本规格修复） |
| G2 | Batch：实时进度、真实暂停/恢复/取消、日志分级、参数覆写、取消后清理部分文件 | Cycle 4 验收标准 | 缺口（T4） |
| G3 | 质量红线：三态覆盖、try/catch+toast、无 console.error、TS strict 无新增、clippy 无新增、新功能有测试、前后端类型对齐 | spec 第 9 章 | 沿用为本规格硬约束 |
| G4 | 构建：一行命令构建、CI 流水线 | Cycle 5 | 已有，扩展 zip 步骤 |
| G5 | 性能：首屏 < 2s（zip 包实测）；主 chunk < 500 kB | Cycle 6 + benchmarks.md | 主 chunk 538.59 kB 为**已知未达标项**（如实记录，不掩盖）；首屏待 zip 包实测 |

### 层 2：高精度设计目标（depth-analysis 2026-07-19 + imgcore 架构）

| # | 目标 | 依据 |
|---|------|------|
| G6 | 端到端 32 位浮点管线：`ImageF32`（`AlignedVec<f32>`、64 字节行对齐）贯穿解码→处理→编码，无 8-bit 中间降级 | depth-analysis §3 |
| G7 | RAW 工作流：libraw-rs 解码 → f32 域 | imgcore-io `raw` feature |
| G8 | 色彩管理：`ColorSpaceTag` + ICC + Orientation + 预乘 Alpha + GainMap 全程保留 | `ImageF32` 字段 |
| G9 | 元数据保留：EXIF（kamadak-exif）读写 | imgcore-io `meta` feature |

### 层 3：第三方库无降级

| # | 目标 | 当前状态 |
|---|------|---------|
| G10 | 完整 codec 栈注册：image 0.25（jpeg/png/tiff/webp）+ libraw-rs + jpegxl-rs + ravif + libheif-rs + kamadak-exif 全部 reader/writer 装入 CodecRegistry | **缺失**：`CodecRegistry::new()` 为空表，全代码库无 register 调用（T1） |
| G11 | 真实算子：imgcore-ops-builtin 全部 10 算子真实执行 | 算子已真实，缺接线（T2） |
| G12 | 前端版本基线：React 19 / Fluent 2 / React Flow 12 / Zustand 5 / Vite 5 不降级 | 满足 |
| G13 | 并行调度：rayon + tokio（imgcore-tasks）保持 | 满足 |

### 层 4：性能基线（benchmarks.md）

| # | 目标 | 状态 |
|---|------|------|
| G14 | `cargo bench` 三组基准（dag/io/ops）可复现且不退化 | 已建立（T8 复跑） |
| G15 | 真实执行引擎纳入基准验证 | 新增（T8） |

### 本轮验收增强

| # | 目标 |
|---|------|
| G16 | E2E 基于 zip 包解压后运行（窗口可见、非 headless），真实图像全链路验证 |
| G17 | `files_open_dialog` 真实化（tauri-plugin-dialog）——导入主入口不可降级 |
| G18 | `system_geocode` 保持 not_implemented（明确标注、文档说明）——唯一允许的"已声明不可用"项 |

## 3. 现状盘点与缺口清单

### 3.1 已真实实现（不动）

- `presets_list` / `presets_get`、`settings_get` / `settings_set`（含持久化）
- `batch_start`（真实调度：rayon 并行 BatchTask，但见 3.2 关键发现）
- `pipeline_validate`（图结构校验）
- `system_ping`、`files_*` 大部分（293 行）
- `imgcore-dag`：`evaluate_graph` / `execute_layer_parallel`（含脏标记与缓存，已有基准验证）
- `imgcore-ops-builtin`：10 个真实算子 + `register_all(OpRegistry)`
- `imgcore-tasks`：`ProgressChannel`（已创建未接入）、`CancelToken`（已生效）、`BatchError` 文件级隔离

### 3.2 关键发现（设计输入）

1. **`CodecRegistry::new()` 是空表**——全代码库无任何 `register_reader/writer` 调用；`registry.read()` 必然返回 `Unsupported`。BatchTask 的真实处理路径在 Tauri 后端实际全部失败；imgcore-tasks 测试通过是因为测试自建注册表。
2. **`BatchTask.apply_preset` 是 pass-through**——注释 "Full DAG reconstruction will be implemented in SP4"，输出 = 输入原样拷贝，preset 的 DAG 从未执行。
3. **`pipeline_execute` 是 mock**——100ms sleep 后发 "ok" 事件（`pipeline.rs:363-366`）。
4. **`preview_request` 是 mock**——50ms sleep 后发 ok，`image_url` 恒为 null。
5. **`batch_status` 硬编码 idle**、`batch_retry` 空函数、`BatchScheduler.pause/resume` 是 stub、`batch_params` 硬编码默认值。
6. **`presets_save` 不持久化**（缺 `save()` 调用）；`system_info`/`system_diagnostics` 硬编码 0。
7. **`files_open_dialog` not_implemented**（capabilities 已含 `dialog:default`，只缺依赖与实现）。
8. **E2E fixture 图片全部缺失**（只有空 `.gitkeep`，15+ 处 `setInputFiles` 必失败）。
9. **前端无独立日志 store**（`TimelineEntry` 定义在 useBatchStore 内，`success/error` 级别无写入方，`log_error` 事件被丢弃）。
10. **E2E 无数据隔离**（跑在真实 `~/.local/share/dev.imgcore.app/`）。

### 3.3 缺口清单

| # | 缺口 | 归属任务 |
|---|------|---------|
| K1 | codec 注册表为空 | T1 |
| K2 | 图恢复（PersistedGraph → Graph）缺失 | T2 |
| K3 | pipeline_execute / preview_request mock | T2 |
| K4 | 日志不可追溯（无日志环、log_error 被丢弃） | T3 |
| K5 | batch：进度不上报 / pause-resume stub / retry 空 / 取消不清理 / pass-through | T4 |
| K6 | presets_save 不持久化、system_* 硬编码、files_open_dialog、batch_start 契约（前端发 'default' 字符串） | T5 |
| K7 | 无 zip 软件包 | T6 |
| K8 | E2E：fixture 缺失、无日志体系、无监控扩展、无数据隔离、空壳测试、旧架构 | T7 |
| K9 | 文档与基准过期 | T8 |

## 4. 总体架构

```
┌─ 前端 (React 19 / TS) ─────────────────────┐
│ Library/Develop/Batch 视图 + Zustand 8 store │
│ useLogStore（第 9 store）+ LogView           │
│ 真实图片导入 → 管线编辑 → 执行 → 预览/导出     │
└───────────── Tauri invoke / event ─────────┘
┌─ imgcore-tui（Tauri 命令层，仅接线）─────────┐
│ pipeline_execute/status/logs（真实执行）       │
│ batch_start/status/retry/pause/resume（真实）  │
│ presets_save（持久化）/ settings / system     │
│ files_open_dialog（tauri-plugin-dialog）      │
│ log_buffer（日志环）+ log_entry 事件           │
└───────────── 库层复用 ──────────────────────┘
┌─ 核心库（不改执行逻辑，只补接线）─────────────┐
│ imgcore-io      CodecRegistry ← register_all  │
│ imgcore-dag     evaluate_graph（已有）         │
│ imgcore-tasks   BatchScheduler + 图恢复        │
│ imgcore-ops-builtin  10 算子（已真实）         │
│ imgcore-state   PersistedGraph（存储格式）     │
└──────────────────────────────────────────────┘
```

## 5. 任务 T1：codec 全量注册

**归属**：imgcore-io、imgcore-tui

- `imgcore-io` 新增 `pub fn register_all_builtin(registry: &mut CodecRegistry)`，受 feature 门控注册全部 reader/writer：
  - `std`：`StdImageReader` + `StdImageWriter`（jpeg/png/tiff/webp，image crate 0.25）
  - `raw`：`LibRawReader`
  - `jxl`：Jxl reader/writer（jpegxl-rs）
  - `avif`：Avif reader/writer（ravif）
  - `heif`：Heif reader/writer（libheif-rs）
- `AppStateHandle::new`（imgcore-tui/src/state.rs:34）改为调用 `register_all_builtin(&mut registry)`；`ThumbnailGenerator` 共用同一 registry
- **单元测试**：程序生成真实 JPEG/PNG/TIFF/WebP fixture → `registry.read` → 断言宽高/格式 → `registry.write` → 再 read 回环断言成功；JXL/AVIF/HEIF 视 imgcore-test-utils 既有 fixture 可用性纳入（如无 fixture 则记录为已声明缺口，E2E 不覆盖）
- **验收**：任一 codec 注册缺失或读写失败 → FAIL

## 6. 任务 T2：图恢复 + pipeline/preview 真实执行

**归属**：imgcore-tasks（新 `execution.rs`）、imgcore-tui（pipeline.rs、preview.rs）

### 6.1 图恢复（pipeline 与 batch 共用，DRY）

```rust
pub fn build_graph_from_persisted(
    persisted: &PersistedGraph,   // active_pipeline 或 preset.graph
    input: Arc<ImageF32>,          // 解码后的活动图片（32 位浮点域，G6）
    op_registry: &OpRegistry,
) -> Result<Graph, GraphBuildError>
```

- 遍历 `persisted.nodes`（仅 `enabled == true`；disabled 节点记 `node_skipped` 日志）：`op_id` → `op_registry.get()` → `clone_box()` → `set_params(node.params)` → `graph.add_node`
- 遍历 `persisted.edges` → `graph.add_edge`（Uuid 映射）
- 无 input 节点时注入 `MemoryInput`；无 output 节点时注入 `MemoryOutput`（sink 取结果）
- 图构建失败（op_id 未注册等）→ `GraphBuildError` → 新错误码 `operator_not_found`

### 6.2 pipeline_execute（替换 mock）

1. 校验 `active_pipeline` 非空 + 活动文件存在（`file_not_found`）
2. `registry.read` 解码活动文件 → `ImageF32`
3. `build_graph_from_persisted` + `evaluate_graph`（执行状态写入共享状态：`running` + 开始时间）
4. 从 `MemoryOutput` 取结果 → PNG 编码 → `app_data/render_cache/<execution_id>.png`
5. 事件 `preview_updated { status: "ok", image_url: "asset://...png" }`
6. 执行日志写日志环；失败 → `error` 事件 + `error_summary`

### 6.3 pipeline_status / pipeline_logs

- `pipeline_status`：真实状态（idle/running/done/error + `execution_time_ms` + 节点/边数）
- `pipeline_logs`：从日志环按 `execution_id` 过滤（`max_count` 截断）

### 6.4 preview_request（替换 mock）

- 复用同一执行路径（图恢复 + evaluate + 渲染缓存），事件携带真实 `image_url`
- 前端 `PreviewView` 补 `asset://` 图片显示

### 6.5 单元测试

- **数学精确断言**（32 位浮点域）：构造全灰 0.5 图像 → exposure +1EV → 断言输出像素 ≈ 0.5×2（f32 容差）
- 图恢复：节点/边/参数/禁用/缺失 input-output 注入全覆盖
- `operator_not_found`：未注册 op_id → 错误

## 7. 任务 T3：前后端双日志 + 路径指纹基础

**归属**：imgcore-tui（新 `log_buffer.rs`）、imgcore-io/imgcore-dag/imgcore-tasks（tracing 点）、前端（useLogStore、LogView、events）

### 7.1 库层日志（tracing 原生，证据在库层产生）

- `imgcore-io` reader/writer 内（紧邻第三方库调用点）：
  - `decode_done`：`format` / 宽高 / `library`（实际库名：`libraw`、`image/jpeg`、`jpegxl`、`ravif`、`libheif`）/ 耗时
  - `encode_done`：格式 / 字节数 / 库名 / 耗时
- `imgcore-dag` executor：`evaluate_start` / `evaluate_done` / `layer_done`
- `imgcore-tasks` scheduler：`batch_started` / `batch_paused` / `batch_resumed` / `batch_cancelled` / `batch_retried` / `batch_completed`
- `imgcore-ops-builtin` 各算子 process 内：`op_process`（op_id / 耗时）
- mock 路径无法产生这些日志——路径指纹的证据基础

### 7.2 后端日志环（imgcore-tui/src/log_buffer.rs）

```rust
pub struct LogEntry {
    pub ts: i64, pub level: LogLevel,     // info | success | warn | error
    pub code: String, pub message: String,
    pub batch_id: Option<Uuid>, pub file_id: Option<Uuid>,
    pub execution_id: Option<Uuid>, pub node_id: Option<Uuid>,
    pub duration_ms: Option<u64>,
}
```

- 容量 512 RingBuffer；Tauri 启动时安装 tracing subscriber（fmt + 自定义 layer 写日志环）——库层所有 tracing 事件自动入环
- **每写入一条即推送 Tauri 事件 `log_entry { entry: LogEntry }`**（前端实时通道）

### 7.3 前端日志体系

- **`useLogStore`**（新，第 9 store）：`logs: LogEntry[]`（容量 1000 环形）；`add` / `addMany`（log_entry 批量）/ `clear` / `byCode`
- 三路写入：
  1. `log_entry` 事件（后端）→ `addMany`
  2. `log_error` 事件（现被丢弃，改为接入，level 按 severity 映射）
  3. 前端自身：`api/client.ts` invoke 包装器（成功/失败/耗时，code=`invoke_ok`/`invoke_error`）、api/events.ts 各 kind 接收记录、UI store action（selectFile/addOpNode/execute/sendToBatch/pause/resume/cancel/retry）
- **实时流双通道**：store 层维护 `window.__E2E_LOG_STREAM`（追加式数组 + `__E2E_LOG_EVENT` CustomEvent）——Playwright 零渲染延迟读取；DOM 通道（LogView）仅用于断言
- **`LogView`**（BatchLog 升级）：数据源换为 useLogStore；筛选器含 `warn` 与 `source`（frontend/backend）；每条 `data-testid="log-entry"` + `data-code` + `data-level` + `data-source` 属性
- 类型迁移：`TimelineEntry`（useBatchStore 内）迁移到 `frontend/src/types/log.ts`（统一 `LogEntry`，含 `warn`，两 store 共用）

## 8. 任务 T4：batch 全链路真实化

**归属**：imgcore-tasks（batch.rs、task.rs、新 pause.rs）、imgcore-tui（batch.rs）

### 8.1 BatchTask pass-through 移除

- `apply_preset` 改用 `build_graph_from_persisted(preset.graph, image, op_registry)` + `execute_layer_parallel`，输出 = sink 节点结果 → 编码写盘
- 日志点与 pipeline 共用（同一路径指纹 CP1-6）

### 8.2 进度上报

- `BatchScheduler.run` 每文件完成 `progress.send(BatchProgress{...})`（接入既有 ProgressChannel）
- tui 启动时订阅 ProgressChannel → 转发 `batch_progress` 事件（payload 按现有 `BatchProgressPayload`，新增 `logs: LogEntry[]` 增量字段——自上次发送以来的新日志条目）
- `batch_status`：从 batch 历史记录 + 实时进度读取真实值（state/items 逐文件/stages/elapsed/eta）

### 8.3 暂停/恢复/取消

- 新增 `PauseToken`（AtomicBool，挂 BatchScheduler）：`pause()`/`resume()` 置位/复位；`par_iter` 每文件前检查——**文件粒度暂停**（当前文件跑完即停），日志 `batch_paused`/`batch_resumed`
- 取消（已有 CancelToken）：scheduler 记录已写路径，取消时**删除已生成部分文件**（Cycle 4 验收标准），日志 `batch_cancelled`

### 8.4 batch_retry

- AppState 增加 batch 历史：`BatchRecord { batch_id, preset, output_dir, file_ids, started_at, items: Vec<ItemRecord{file_id, status, error}> }`
- `batch_retry(batch_id, file_ids)`：对指定文件重新调度（受 `retry_count` 上限约束，默认 3），日志 `batch_retried`

### 8.5 batch_start 契约修正

- 前端 `startBatchV2` 传真实 `preset_id`（当前发送 `'default'` 字符串导致 UUID 反序列化失败）；`preset_id` 为 nil 时用 `active_pipeline` 构建 preset
- `batch_params`：返回当前生效参数（batch 历史最近一次，替换硬编码默认值）

### 8.6 单元测试

- 进度事件流：mock ProgressChannel 订阅 → run → 断言事件序列
- pause/resume：大任务中 pause → 断言 done 停止推进 → resume → 继续
- cancel 清理：run 中 cancel → 断言已写文件被删除
- retry：失败文件重调度成功计数

## 9. 任务 T5：小型补全

| 命令 | 现状 | 补全 |
|------|------|------|
| `presets_save` | 只改内存 | + `dirty` 标记 + `save()` 持久化（日志 `preset_saved`，CP10） |
| `system_info` | 硬编码 0 | 真实：`thumbnail_cache_count`（ThumbnailCache 统计）、`process_mb`（`/proc/self/status` RSS）、`preview_cache_mb` |
| `system_diagnostics` | 硬编码 0 | 真实：`dag_nodes`/`dag_edges`（active_pipeline）、`loaded_plugins`（OpRegistry list）、`recent_logs`（日志环） |
| `files_open_dialog` | not_implemented | `tauri-plugin-dialog`（capabilities 已含 `dialog:default`）：打开文件对话框 → 返回选中路径 → 加入 library；日志 `dialog_opened`（CP11） |

**测试**：presets_save 持久化回环（save → 重载 state → 存在）；system_info 数值 > 0；files_open_dialog 返回路径。

## 10. 任务 T6：zip 完整软件包

**归属**：scripts/package.sh（新）、Makefile.toml

1. `cargo build --release -p imgcore-tui --features tauri-backend`（前端资源嵌入二进制）
2. 组装 `release/imgcore-<version>-linux-x64/`：`imgcore` 二进制 + `README.md` + `LICENSE` + `icons/icon.png`
3. `zip -r -9 release/imgcore-<version>-linux-x64.zip`
4. 完整性校验：`unzip -t` 全项通过 + 二进制存在且为 ELF 可执行（`file` 检查）——运行级冒烟由 E2E global-setup 承担（解压后启动 + tauri-driver 连接成功即冒烟通过，避免依赖应用实现 CLI 参数）
5. Makefile.toml 新增 `package` 任务（依赖 `build-release`）；版本号取 Cargo.toml（单一来源）

## 11. 任务 T7：E2E 测试基础设施

### 11.1 设计原则（对应四点要求）

| 要求 | 机制 |
|------|------|
| 可维护性 | selectors.ts 单点 + action 原语封装 + 版本对齐检查——UI 变更只改一层 |
| 可扩展性 | 新测试 = 组合原语；新功能 = 新增 action + 新 spec；监控插件化（BaseMonitor 接口） |
| 任意测试序列 | 序列组合器：静态 / 受控随机（seed 可复现）/ 条件 / 循环 / 任意嵌套 |
| 实时异常检测 | M1-M9 监控每测试自动生效 + afterEach 全局 AND 断言 + 双通道日志流 |

### 11.2 目录结构

```
frontend/e2e/
├── selectors.ts              # 全部 data-testid 常量（{view}-{element}-{state} 规范）
├── version.ts                # 重构：应用版本约束 + E2E 自检计数（启动时自动统计）
├── global-setup.ts           # 改：zip 解压启动 + 版本检查 + fixture 校验 + 数据隔离
├── global-teardown.ts        # 已有（保留，补证据归档）
├── playwright.config.ts      # 已有（补 JSON reporter、workers:1 显式）
├── fixtures/
│   ├── real/                 # 版本化真实图片（git 提交）+ manifest.json
│   ├── generate-fixtures.mjs # 生成器（幂等：manifest 比对一致跳过）
│   └── README.md
├── actions/                  # 操作原语库（index/files/pipeline/batch/preset/dialog/asserts）
├── sequences/                # composer.ts（runSequence/runRandomSequence/when/repeat）+ presets.ts
├── monitors/                 # LogMonitor/EventStallMonitor/UnexpectedToastMonitor/WatchdogFactory
├── helpers/                  # app.ts（fixture 三件套）/assertions.ts/env.ts（路径常量）
├── watchdog/                 # 已有 7 文件（零改动）
├── specs/                    # 13 现有（一次性迁移）+ 3 新增
└── docs/testing/e2e-guide.md # 维护手册
```

### 11.3 操作原语规范

- 签名 `(page: Page, ...args) => Promise<void>`；三步骤：定位（selectors.ts）→ 操作 → **内部自检**（断言预期 UI 状态）
- 原语清单见设计节 4.3 表（files 5 个、pipeline 7 个、batch 6 个、preset 2 个、dialog 2 个、asserts 3 个）
- **一次性迁移**：现有 13 spec 全部选择器引用替换为 selectors.ts 常量 + 操作改走原语；迁移完成后 grep 校验无裸选择器字符串；4 个空壳测试（category filter / log level filter / crop / invoke recovery）补齐有效断言

### 11.4 序列组合器

```ts
runSequence(page, steps: Step[], opts?)                    // 静态
runRandomSequence(page, { seed, rounds, opPool, fileIndices, ... }) // 受控随机（mulberry32，可复现）
when(predicate, thenSteps, elseSteps?)                     // 条件分支
repeat(steps, times)                                       // 循环
```

- 每步自动：M3 步骤超时（默认 15s）+ 完成记录
- 失败上下文：步骤栈 + 日志尾部 20 条 + 已触发告警
- 预置序列：`fullWorkflow`、`batchLifecycle`

### 11.5 实时异常监控（M1-M9）

| # | Monitor | 检测 | 触发 |
|---|---------|------|------|
| M1 | ConsoleMonitor | console.error / pageerror | ERROR |
| M2 | ProcessMonitor | WebDriver 连接丢失（2s 心跳） | CRITICAL |
| M3 | TimeoutWatchdog | 步骤超时 15s / 测试兜底 60s | TIMEOUT |
| M4 | DOMMonitor | error-boundary / 错误对话框 | WARN |
| M5 | LogKeywordMonitor | panic / invoke failed / permission denied / timed out | 按规则 |
| M6 | BehaviorMonitor | 行为降级（DOM 指纹/状态转换/元素响应） | ANOMALY |
| M7 | LogMonitor（新） | `window.__E2E_LOG_STREAM` 零延迟轮询：error 级 → ERROR；`degraded` → ANOMALY；指纹码累计 | ERROR/ANOMALY |
| M8 | EventStallMonitor（新） | `batch_progress` 推进停滞 10s（paused/cancelled 排除，stallMs 可配） | TIMEOUT |
| M9 | UnexpectedToastMonitor（新） | 未标记 toast 出现（`markExpectedToast` 声明预期） | ANOMALY |

**fixture 三件套**（helpers/app.ts）：beforeEach 全装配自动 arm + afterEach 全局 AND 断言（无 console.error / 无 error 级日志 / 无 degraded / 无未预期 toast / 无未处理异常 / 无 M2-M9 触发）+ 60s 兜底强制终止。

### 11.6 数据隔离（G5 修订）

- global-setup 设置 `XDG_DATA_HOME=.e2e-run/data`（Linux 标准覆盖 Tauri app data）→ 测试完全隔离、可复现、不污染真实用户数据
- 每次 setup `rm -rf .e2e-run/` 保证干净；teardown 归档数据目录作证据

### 11.7 失败归因分类器（G4 修订）

失败报告自动标注：`[CAUSE: Regression]`（断言失败/监控触发 → 产品问题）/ `[CAUSE: TestMaintenance]`（选择器未找到/fixture 缺失 → 提示检查 selectors.ts、fixtures）/ `[CAUSE: Infrastructure]`（tauri-driver 连接失败/zip 缺失/版本不匹配 → 提示检查环境）。

### 11.8 fixtures 规范

- `generate-fixtures.mjs`：`gradient-1920x1080.{png,jpg,tiff,webp}`（渐变压测图，含纯色块），每张附 manifest（宽高/格式/字节数/SHA-256）
- 幂等生成 + git 提交（不依赖运行期生成）
- 用途矩阵：JPEG/PNG 全链路 E2E；TIFF/WebP codec 覆盖（断言 `encode_done` 库名）；像素级断言在 Rust 集成测试层（E2E 层用 `expectFileDiffers` 文件字节级不等）

### 11.9 测试用例清单

- **修复现有 13 spec**（fixture 路径 + 空壳补齐 + 迁移）
- **`10-backend-real.spec.ts`**（新，静态序列）：导入 4 图 → 管线（exposure+contrast）→ 执行 → 指纹链 CP1-6+FP1-4 → batch 4 图 → CP7-9+FP5 → 暂停/恢复/取消（CP8 + 产物清理断言）→ 重跑 → retry（CP9）→ savePreset + 重启断言（CP10）→ dialog（CP11）→ 最终 `expectNoLogEntry('degraded')`（CP12）
- **`11-sequence.spec.ts`**（新，动态序列）：seed=20260731 × 3 轮，随机算子组合 × 随机文件子集，每轮指纹全命中（可复现）
- **`12-watchdog-self.spec.ts`**（新，监控自测）：模拟 console.error / error 级日志 / 事件停滞 / 意外 toast → 断言 M1/M7/M8/M9 触发；注入 degraded → `test.fail()` 验证全局断言捕获（证明检测器工作）

### 11.10 版本对齐与可维护性

- `version.ts`：`compatibleApp` 范围检查（global-setup 断言应用版本在范围内，超范围明确报错）；spec/test 计数改为启动时自动统计（不手写常量）
- UI 变更维护流程（写入 e2e-guide.md）：data-testid 变更 → 只改 selectors.ts；交互变更 → 只改 action；新功能 → 新 action + 新 spec；版本升级 → compatibleApp + fixture manifest

## 12. 任务 T8：回归验证 + 文档

| 层 | 验证 | 门禁 |
|----|------|------|
| Rust | 现有 108 + 新增（T1/T2/T4/T5 覆盖） | `cargo test` 全过 |
| 前端 | 现有 vitest + 新增（useLogStore/LogView） | `npm test` 全过 |
| 质量门 | tsc/clippy/eslint | `scripts/check.sh` 全绿 |
| 基准 | `cargo bench` 三组 + 执行引擎纳入 dag_eval_10_nodes | 与基线无退化 |
| E2E | 13 迁移 + 3 新增，全部基于 zip 包 | `npm run test:e2e` 全过 |
| 文档 | `commands.md` 移除"后端限制"如实更新；`docs/dev/verification.md`（新，指纹清单）；`benchmarks.md` 更新；`docs/testing/e2e-guide.md`（新） | 人工核对 |

## 13. 路径指纹验证清单

**规则：AND——全部命中才 PASS，任一缺失 FAIL（输出缺失项清单）。**

### 后端检测点（CP，证据源：system_diagnostics.recent_logs + pipeline_logs）

| CP | 路径点 | 证据（code + 第三方库输出） |
|----|--------|------------------------------|
| CP1 | 文件解码 | `decode_done` + `library=<libraw\|image/jpeg\|jpegxl\|ravif\|libheif>` + format + 宽高 |
| CP2 | 图构建 | `graph_build` + node_count/edge_count 匹配 UI 图 |
| CP3 | 算子执行 | `op_process` + op_id（每算子一条） |
| CP4 | 参数生效 | `params_applied` + 参数值 |
| CP5 | 编码 | `encode_done` + library + 格式 + 字节数 |
| CP6 | 写盘 | `write_done` + 路径 + 字节数 + 文件存在 |
| CP7 | 调度状态机 | `batch_started` → `batch_completed` 顺序 |
| CP8 | 暂停/恢复/取消 | `batch_paused` / `batch_resumed` / `batch_cancelled` |
| CP9 | 重试 | `batch_retried` + 重调度 |
| CP10 | 持久化 | `preset_saved` + 重启后存在 |
| CP11 | 打开对话框 | `dialog_opened` + tauri-plugin-dialog 调用 |
| CP12 | 无降级 | 全流程无 `degraded` 日志 |

### 前端检测点（FP，证据源：useLogStore DOM + 应用状态）

| FP | 路径点 | 证据 |
|----|--------|------|
| FP1 | 文件导入 | `files_add` invoke 成功记录 |
| FP2 | 节点添加 | `pipeline_add_node` 成功记录 + graph_build 节点数一致 |
| FP3 | 执行触发 | `pipeline_execute` 记录 + `preview_updated{status:ok, image_url}` |
| FP4 | 预览显示 | PreviewView `<img src="asset://...">` naturalWidth > 0 |
| FP5 | batch 流程 | `batch_start` 记录 + `batch_progress` 事件日志序列 |
| FP6 | 日志可见 | LogView 中后端日志条目（含第三方库名）DOM 可见 |

## 14. 错误处理总表

| 场景 | 处理 | 层 |
|------|------|-----|
| 执行失败（decode/evaluate/encode） | error 日志（含错误码）→ status:"error" 事件 → 前端 toast | 后端/前端 |
| 算子未注册 | 新错误码 `operator_not_found`，图构建失败 | 后端 |
| batch 单文件失败 | 文件级隔离（TaskResult::failure），失败进 retry 集 | 后端 |
| 取消 | CancelToken 中断 + 清理部分产物 | 后端 |
| 暂停 | 文件粒度（当前文件跑完即停） | 后端 |
| 重试 | retry_count 上限（默认 3） | 后端 |
| 前端 invoke 失败 | ApiError 解析 + toast + 双日志 | 前端 |
| E2E 失败 | 归因分类器（Regression/TestMaintenance/Infrastructure） | E2E |

## 15. 验收标准

```
□ 后端零 mock：pipeline_execute / preview_request / batch 全部真实执行（代码审查确认无 sleep mock / pass-through / stub 注释）
□ G10：CodecRegistry 注册全部 6 类 codec（单元测试回环通过）
□ 路径指纹：CP1-12 × FP1-6 全命中（10-backend-real.spec.ts PASS）
□ 动态序列 3 轮全命中（11-sequence.spec.ts PASS）
□ 监控自测 4 项触发断言通过（12-watchdog-self.spec.ts PASS）
□ E2E 全套基于 zip 解压运行，窗口可见，无 degraded 日志
□ release/imgcore-<version>-linux-x64.zip 构建 + unzip -t + 冒烟通过
□ 现有 13 spec 迁移完成（grep 校验无裸选择器字符串）+ 空壳补齐
□ 测试数据隔离（XDG_DATA_HOME 覆盖，不污染真实用户数据）
□ cargo test / npm test / check.sh 全绿
□ cargo bench 与基线无退化
□ 文档：commands.md 如实更新、verification.md、e2e-guide.md、benchmarks.md
□ system_geocode 保持 not_implemented 且文档明确标注（唯一允许降级项）
```

## 16. 工作量估算

| 任务 | 规模 | 说明 |
|------|------|------|
| T1 codec 注册 | 小 | 注册函数 + 接线 + 回环测试 |
| T2 图恢复 + 执行 | 大 | 图恢复 + pipeline/preview 真实化 + 数学断言测试 |
| T3 日志体系 | 中 | 库层 tracing + 日志环 + log_entry + useLogStore + LogView |
| T4 batch 真实化 | 大 | 进度/pause/cancel 清理/retry/契约 + 测试 |
| T5 小型补全 | 小 | 5 个命令 |
| T6 zip 打包 | 小 | package.sh + Makefile |
| T7 E2E 基础设施 | 大 | 新架构 + 迁移 13 spec + 3 新 spec + fixtures |
| T8 回归 + 文档 | 中 | 全量验证 + 4 文档 |

> 估算基于 TDD：每个任务含测试先行、subagent 实现、review 循环（沿用既有 SDD 流程，计划阶段细化）。
