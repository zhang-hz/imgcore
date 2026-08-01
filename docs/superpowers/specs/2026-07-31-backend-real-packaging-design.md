# imgcore 后端真实化 + 完整软件包 + E2E 基础设施 — 设计规格 v2.0

> **版本**: 2.0（接口级规格，重写于 2026-07-31）
> **状态**: 待审阅
> **最后更新**: 2026-07-31
> **基于**: GUI V2 集成交付设计 (2026-07-29) + 6 个 Cycle 交付物 + 无降级目标基线 + 深度代码事实核查
> **技术栈**: Tauri v2 + React 19 + TypeScript strict + Vitest 4 + Playwright + tauri-driver
> **核心原则**: 后端零 mock 零桩、全链路无功能降级、第三方库无降级、真实构建软件包、E2E 基于完整包运行、路径指纹全命中验证（AND）
> **关联文档**: `docs/api/commands.md`、`docs/dev/benchmarks.md`、`docs/depth-analysis-2026-07-19.md`、`docs/superpowers/plans/2026-07-31-cycle-6-docs-polish.md`

---

## 目录

1. [背景与目标](#1-背景与目标)
2. [无降级目标基线](#2-无降级目标基线)
3. [现状深度盘点（代码级事实）](#3-现状深度盘点代码级事实)
4. [总体架构](#4-总体架构)
5. [任务 T0：算子目录统一（前置，新发现）](#5-任务-t0算子目录统一前置新发现)
6. [任务 T1：codec 全量注册](#6-任务-t1codec-全量注册)
7. [任务 T2：图恢复 + pipeline/preview 真实执行](#7-任务-t2图恢复--pipelinepreview-真实执行)
8. [任务 T3：前后端双日志体系](#8-任务-t3前后端双日志体系)
9. [任务 T4：batch 全链路真实化](#9-任务-t4batch-全链路真实化)
10. [任务 T5：小型补全](#10-任务-t5小型补全)
11. [任务 T6：zip 完整软件包](#11-任务-t6zip-完整软件包)
12. [任务 T7：E2E 测试基础设施](#12-任务-t7e2e-测试基础设施)
13. [任务 T8：回归验证 + 文档](#13-任务-t8回归验证--文档)
14. [路径指纹验证清单](#14-路径指纹验证清单)
15. [错误码全表](#15-错误码全表)
16. [事件契约全表](#16-事件契约全表)
17. [数据兼容与迁移](#17-数据兼容与迁移)
18. [风险与缓解](#18-风险与缓解)
19. [验收标准（可度量）](#19-验收标准可度量)
20. [工作量估算](#20-工作量估算)

---

## 1. 背景与目标

imgcore 已通过 6 个 Cycle 完成 GUI V2 的 UI、文档与构建基础，但**后端执行链从未真实贯通**：前端构建的管线图与后端真实算子之间无连接（算子 id 体系断裂）、codec 注册表为空、批处理输出为输入原样拷贝、预览为 sleep mock、日志不可追溯、无真实安装包。本规格以代码级事实为准，定义零 mock 真实化的全部接口与验收。

| # | 目标 | 验收判据 |
|---|------|---------|
| A1 | 后端真实可用，全链路无功能降级 | 路径指纹 CP1-12 × FP1-6 全部命中（AND） |
| A2 | 第三方库无降级 | 6 类 codec 全量注册并真实调用（日志含库名证据） |
| A3 | 高精度设计目标无降级 | 端到端 32 位浮点域处理，无 8-bit 中间降级路径 |
| A4 | 真实构建完整软件包（zip） | `release/imgcore-<version>-linux-x64.zip` 可解压运行 |
| A5 | E2E 基于完整软件包运行 | 全部 spec 从 zip 解压目录启动，窗口可见 |
| A6 | E2E 基础设施：可维护/可扩展/任意序列/实时异常检测 | 见第 12 节 |

## 2. 无降级目标基线

验收判据按四层组织，任何一层不达标即视为降级。

### 层 1：原始设计目标（2026-07-29 spec 第 3-9 章）

| # | 目标 | 来源 | 当前状态 |
|---|------|------|---------|
| G1 | 全流程真实可用：Library 选片 → Develop 真实调参 → Batch 真实导出 | Cycle 1-4 验收标准 | 断裂（T0+T2+T4） |
| G2 | Batch：实时进度、真实暂停/恢复/取消、日志分级、参数覆写、取消后清理部分文件 | Cycle 4 验收标准 | 缺口（T4） |
| G3 | 质量红线：三态覆盖、try/catch+toast、无 console.error、TS strict 无新增、clippy 无新增、新功能有测试、前后端类型对齐 | spec 第 9 章 | 沿用为硬约束 |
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
| G10 | 完整 codec 栈注册：image 0.25（jpeg/png/tiff/webp）+ libraw-rs + jpegxl-rs + ravif + libheif-rs + kamadak-exif 全部装入 CodecRegistry | **缺失**：`CodecRegistry::new()` 空表，全代码库无 register 调用（T1） |
| G11 | 真实算子：imgcore-ops-builtin 全部 10 算子真实执行 | **断裂**：前端不可见、id 不一致（T0+T2） |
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

## 3. 现状深度盘点（代码级事实）

### 3.1 算子生态三套断裂体系（本规格最重要的发现）

| 体系 | 位置 | 内容 | id 命名 |
|------|------|------|---------|
| A：前端可见列表 | `crates/imgcore-tui/src/commands/operators/operators_data.rs`（`all_operators()`，14 个） | raw_input / transform / colorspace / lut3d / lens_correct / ai_denoise / exif_rw / gps_set / time_shift / heif_encoder / jxl_encoder / avif_encoder / tiff_encoder / png_encoder | `builtin:*` |
| B：schema 支持 | `operators_schema`（`mod.rs:89-95`） | **仅 2 个**：exposure、tone_curve（`builtin:*`，列表 A 中不存在这两个） | `builtin:*` |
| C：真实可执行 | `imgcore-ops-builtin/src/registry.rs`（`register_all`，10 个） | input / output / exposure / tone_curve / levels / white_balance / contrast / crop_rotate_flip / metadata / color_space | `image.*` |

- A ∩ B = ∅（列表里的 14 个算子没有一个能加载 schema）
- A ∩ C = ∅、B ∩ C = ∅（命名体系完全不同）
- **前端唯一能正常使用的算子是 `builtin:exposure` / `builtin:tone_curve`（B 体系），但它们在执行引擎 C 中不存在** → 即使图恢复接上，`OpRegistry.get("builtin:exposure")` 也返回 None
- 前端点击其余 12 个列表算子 → schema 加载失败 → `console.warn`（`usePluginStore.ts:120`）→ 参数面板空
- E2E 中 `hasText: /exposure/i` 匹配的是 display_name（"Exposure"）而非 id——exposure 卡片实际**不在列表中**，相关 E2E 全部静默跳过（`cycle-1-workflow.spec.ts:41-47` 有 count 检查）
- **结论**：Develop 管线的"添加算子→调参→预览"链路从未真实执行过任何算子；preview_request 的 50ms sleep mock 掩盖了这一事实

### 3.2 执行引擎（imgcore-dag，已真实，直接复用）

| 符号 | 签名 | 位置 |
|------|------|------|
| `Graph::new()` | `pub fn new() -> Self` | `graph.rs:45` |
| `Graph::add_node` | `pub fn add_node(&mut self, op: Box<dyn ImageOp>) -> NodeId` | `graph.rs:50` |
| `Graph::connect` | 节点间建边（src/dst） | `graph.rs:70` |
| `Graph::node_count` / `edge_count` | `usize` | `graph.rs:153/158` |
| `evaluate_graph` | `pub fn evaluate_graph(graph: &mut Graph) -> DagResult<()>`（含脏标记与缓存） | `executor.rs:42` |
| `execute_layer_parallel` | `pub fn execute_layer_parallel(graph: &mut Graph, cancel: &CancelToken) -> Result<(), OpError>` | `imgcore-tasks/src/parallel.rs:27` |
| `CancelToken` | `new()` / `is_cancelled()` / `cancel()` / `reset()` | `imgcore-tasks/src/cancel.rs` |

### 3.3 算子与 I/O 接口（图恢复的组装件）

| 符号 | 签名 | 位置 |
|------|------|------|
| `ImageOp` trait | `id()` / `schema()` / `params()` / `set_params(Value) -> Result<(), SchemaError>` / `process(&OpContext, &[SharedImage]) -> Result<Vec<SharedImage>, OpError>` / `clone_box() -> Box<dyn ImageOp>` | `imgcore-ops-sdk/src/image_op.rs` |
| `OpRegistry::get` | `pub fn get(&self, id: &str) -> Option<&BoxedImageOp>` | `imgcore-ops-sdk/src/registry.rs:67` |
| `MemoryInput::new` | `pub fn new(id: impl Into<String>, image: SharedImage) -> Self`（SharedImage = `Arc<ImageF32>`） | `imgcore-ops-sdk/src/input.rs:30` |
| `MemoryOutput` | 内存 sink，`last()` 取最近输出 | `imgcore-ops-sdk/src/output.rs` |
| `FileOutput` | 磁盘输出（batch 用，destination_path 由参数指定） | `imgcore-ops-builtin/src/ops/output.rs` |
| `ImageReader` trait | `format_name()` / `can_read(&Path)` / `read(&Path, &Value) -> IoResult<(SharedImage, MetaDataBag)>` | `imgcore-io/src/reader.rs` |
| `ImageWriter` trait | `format_name()` / `supported_extensions() -> &[&'static str]` / `write(&Path, &SharedImage, &MetaDataBag, &Value) -> IoResult<()>` | `imgcore-io/src/writer.rs` |
| `CodecRegistry` | `new()`（空）/ `register_reader` / `register_writer` / `read(&Path)` / `write(&Path, ...)`（按扩展名路由） | `imgcore-io/src/registry.rs` |
| `PersistedGraph` | `{ format_version: u32, nodes: Vec<PersistedNode>, edges: Vec<PersistedEdge> }`；`PersistedNode { id: Uuid, op_id: String, params: Value, label, enabled, position }`；`PersistedEdge { id: Uuid, src, src_port, dst, dst_port }` | `imgcore-dag/src/persistence.rs` |

### 3.4 Tauri 命令层事实

| 命令 | 现状 | 证据 |
|------|------|------|
| `pipeline_execute` | mock：100ms sleep + 发 ok（`image_url: None`） | `pipeline.rs:357-380` |
| `pipeline_status` | 恒 `state: "idle"` | `pipeline.rs:413-448` |
| `pipeline_logs` | 恒 `Ok(vec![])` | `pipeline.rs:451-457` |
| `preview_request` | mock：50ms sleep + 发 ok（`image_url: null`） | `preview.rs:28-76` |
| `batch_start` | 真实调度但 `preset_id: Uuid` 反序列化失败（前端发 `'default'` 字符串）；registry 空 → 解码必失败 | `batch.rs:34-80` |
| `batch_retry` | 空函数 | `batch.rs:175-181` |
| `batch_status` | 恒 idle + 空 items | `batch.rs:137-173` |
| `batch_pause/resume` | 调 `BatchScheduler.pause/resume`（stub 占位） | `batch.rs:92-110` + `imgcore-tasks/src/batch.rs:37-45` |
| `batch_params` | 硬编码 `{4, 3, 5, "pause"}` | `batch.rs:190-198` |
| `presets_save` | 内存更新，无 `save()` | `presets.rs:53-65` |
| `system_info` | 硬编码 0 | `system.rs:39-52` |
| `system_diagnostics` | 硬编码 0 + 空数组 | `system.rs:55-70` |
| `files_open_dialog` | `not_implemented` | `files.rs:287-293` |
| `BatchTask.apply_preset` | pass-through：输出 = 输入原样拷贝，注释 "Full DAG reconstruction will be implemented in SP4" | `imgcore-tasks/src/task.rs:83-107` |
| `CodecRegistry::new()` | 空表（无任何 register 调用） | `state.rs:34` |
| `operators_list/categories/schema` | 三套断裂数据（3.1） | `operators/mod.rs` + `operators_data.rs` |
| `logging::init_logging` | 已有 tracing_subscriber（fmt/json + EnvFilter `imgcore=info,warn`）——T3 在其上扩展日志环 layer | `logging.rs` |
| `AppStateHandle` | `{ state: Arc<RwLock<AppState>>, persister, registry, thumb_cache, thumb_gen, batch_scheduler, progress: ProgressChannel, cancel, state_path, dirty }`；`save()`/`load()`/`start_auto_save()`（30s 定时 + dirty 标记） | `state.rs` |
| `state_path` | `PathBuf::from("imgcore-state.json")`（相对 cwd） | `main.rs:24` |

### 3.5 前端事实

| 项 | 现状 | 证据 |
|----|------|------|
| `ApiClient.invoke` | 包装 invoke + ApiError JSON 解析 + `imgcore:api-error` 事件 + console.error；**无日志记录** | `api/client.ts` |
| `useBatchStore.startBatchV2(presetId, fileIds)` | 传 `get().params`（BatchProcessParams）；presetId 来自调用方 | `useBatchStore.ts:289-295` |
| `TimelineEntry` | `{ timestamp, level: 'info'\|'success'\|'error', message }`，定义在 useBatchStore 内；无 `warn` | `useBatchStore.ts:8-12` |
| `log_error` 事件 | 被丢弃（仅 console.error） | `api/events.ts:34-36` |
| `BatchLog` | 读 `useBatchStore.logs`，筛选 all/info/success/error（无 warn） | `components/batch/BatchLog.tsx:77-79` |
| `PreviewView` | 未渲染 `image_url`（mock 从未给过真实 URL） | — |
| store 清单 | useAppStore / useBatchStore / useFilmstripStore / useOverrideStore / usePipelineStore / usePluginStore / useSettingsStore / useToastStore（8 个，无日志 store） | `frontend/src/stores/` |
| E2E fixtures | `fixtures/test-images/` 只有空 `.gitkeep`；13 spec 中 15+ 处 `setInputFiles` 引用不存在的文件 | `frontend/e2e/fixtures/` |
| E2E watchdog | 7 文件 6 monitor（M1-M6）+ 500ms 心跳 + TerminateReason；无自测 | `frontend/e2e/watchdog/` |
| E2E 版本 | `version.ts` 数据过期（9 test/308 断言 vs 实际 13 spec） | `frontend/e2e/version.ts` |
| E2E 数据 | 无隔离：跑在真实 `~/.local/share/dev.imgcore.app/`；state.json 落在 repo 根（cwd） | `global-setup.ts` |

### 3.6 缺口清单

| # | 缺口 | 归属 |
|---|------|------|
| K0 | 算子生态三套断裂体系 | T0 |
| K1 | codec 注册表为空 | T1 |
| K2 | 图恢复（PersistedGraph → Graph）缺失 | T2 |
| K3 | pipeline_execute / preview_request mock | T2 |
| K4 | 日志不可追溯 | T3 |
| K5 | batch：pass-through / 无进度 / pause-resume stub / retry 空 / 取消不清理 | T4 |
| K6 | presets_save / system_* / files_open_dialog / batch_start 契约 | T5 |
| K7 | 无 zip 软件包 | T6 |
| K8 | E2E：fixture 缺失 / 无日志体系 / 监控不足 / 无隔离 / 空壳测试 / 旧架构 | T7 |
| K9 | 文档与基准过期 | T8 |

## 4. 总体架构

```
┌─ 前端 (React 19 / TS) ─────────────────────────────┐
│ Library/Develop/Batch 视图 + Zustand 8 store        │
│ useLogStore（第 9 store）+ LogView + __E2E_LOG_STREAM│
│ 真实图片导入 → 管线编辑（10 个真实算子）→ 执行 → 预览  │
└───────────── Tauri invoke / event（log_entry 新增）─┘
┌─ imgcore-tui（Tauri 命令层，接线层）─────────────────┐
│ operators_* ← OpRegistry（T0 统一）                   │
│ pipeline_execute/status/logs + preview_request（真实）│
│ batch_*（真实）· presets_save（持久化）· system_*      │
│ files_open_dialog（tauri-plugin-dialog）· log_buffer  │
└───────────── 库层（执行与证据来源）──────────────────┘
┌─ 核心库 ────────────────────────────────────────────┐
│ imgcore-io       CodecRegistry ← register_all_builtin│
│ imgcore-dag      evaluate_graph（已有，基准验证）      │
│ imgcore-tasks    build_graph_from_persisted（新）     │
│                  BatchScheduler（进度/pause/retry）   │
│ imgcore-ops-builtin  10 算子 + register_all（唯一真相）│
│ imgcore-state    PersistedGraph / Persister           │
└──────────────────────────────────────────────────────┘
```

**数据流（执行时序，pipeline_execute 示例）**：

```
前端 execute() → pipeline_execute(invoke)
  → 校验 active_pipeline + active_file（file_not_found）
  → registry.read(path) → ImageF32（f32 域，G6）
      └→ tracing decode_done{library, format, width, height, duration_ms}
  → build_graph_from_persisted(graph, image, op_registry)
      └→ 未知 op_id → operator_not_found
      └→ tracing graph_build{node_count, edge_count}
      └→ tracing params_applied{node_id}
  → evaluate_graph(graph)（状态 running 写入共享）
      └→ tracing evaluate_start / layer_done / evaluate_done{duration_ms}
  → MemoryOutput.last() → PNG 编码 → render_cache/<execution_id>.png
      └→ tracing encode_done{library, format, bytes}
      └→ tracing write_done{path, bytes}
  → 事件 preview_updated{status:"ok", image_url:"asset://..."}
  → 状态 done + execution_time_ms
```

## 5. 任务 T0：算子目录统一（前置，新发现）

**目标**：消除三套断裂体系，`imgcore-ops-builtin` 的 `OpRegistry` 成为唯一真相源。

**文件**：
- Modify: `crates/imgcore-tui/src/commands/operators/operators_data.rs`（重写 `all_operators()`）
- Modify: `crates/imgcore-tui/src/commands/operators/mod.rs`（`operators_list` / `operators_categories` / `operators_schema`）
- Modify: `crates/imgcore-tui/Cargo.toml`（+ `imgcore-ops-builtin`、`imgcore-schema` 依赖）
- Test: `crates/imgcore-tui/tests/operators_consistency.rs`（新）

**接口定义**：

```rust
// operators_data.rs 重写：直接由 OpRegistry 派生（运行时构建，删除静态 14 个虚构算子）
pub fn all_operators() -> Vec<OpDescriptor> {
    // 从 imgcore_ops_builtin::registry::register_all 构建的共享 OpRegistry 读取：
    //   for desc in op_registry.list(): OpDescriptor {
    //     id: desc.id,                    // "image.exposure" 等（唯一真相）
    //     display_name: desc.display_name,// "Exposure"（保持英文，E2E hasText 匹配不破坏）
    //     category: desc.category,        // OpCategory 映射（Input/Filter/Transform/Color/Geometry/Metadata/Output）
    //     description/schema 来自各算子 schema_json
    //   }
}

// operators_schema 改为从 OpRegistry + imgcore_schema 读取并转换为前端 OperatorSchema 结构
// （前端 widget 契约不变：Slider/Bool/Enum/Number/Text/Curve；转换层在 imgcore-tui 内）
```

**id 清单（T0 后前端可见且可执行的 10 个算子）**：

| id | display_name | 类别 | schema |
|----|-------------|------|--------|
| `image.input` | Image Input | Input | `imgcore_schema::input_schema()` |
| `image.output` | File Output | Output | `imgcore_schema::output_schema()` |
| `image.exposure` | Exposure | Filter | `exposure_schema()` |
| `image.tone_curve` | Tone Curve | Transform | `tone_curve_schema()` |
| `image.levels` | Levels | Transform | `levels_schema()` |
| `image.white_balance` | White Balance | Color | `white_balance_schema()` |
| `image.contrast` | Contrast | Filter | `contrast_schema()` |
| `image.crop_rotate_flip` | Crop/Rotate/Flip | Geometry | `crop_schema()` |
| `image.metadata` | Metadata | Metadata | `metadata_schema()` |
| `image.color_space` | Color Space | Color | `color_space_schema()` |

**旧数据兼容**（见第 17 节）：执行层维护兼容映射 `builtin:exposure→image.exposure`、`builtin:tone_curve→image.tone_curve`、`builtin:raw_input→image.input`、`builtin:colorspace→image.color_space`；其余 `builtin:*` → `operator_not_found`。

**测试**：
- 一致性：`operators_list` 的每个 id 都能通过 `operators_schema` 取到 schema；每个 id 都在 OpRegistry 中存在（`image.*`）
- 无虚构：`all_operators()` 数量 == 10，id 前缀全为 `image.`
- 前端 widget 契约：转换后的 schema 结构含前端所需全部 widget 类型

**验收**：`operators_list` 返回 10 个真实算子；`operators_schema` 对全部 10 个返回 schema；旧 `builtin:exposure` 请求仍兼容（schema 命令保留 2 个别名分支或统一映射）。

## 6. 任务 T1：codec 全量注册

**文件**：
- Modify: `crates/imgcore-io/src/registry.rs`（+ `register_all_builtin`）
- Modify: `crates/imgcore-tui/src/state.rs`（`AppStateHandle::new` 调用）
- Test: `crates/imgcore-io/tests/codec_roundtrip.rs`（新）

**接口定义**：

```rust
// imgcore-io/src/registry.rs
/// 注册全部内置 reader/writer。受 feature 门控（std/raw/jxl/avif/heif/meta 默认全开）。
pub fn register_all_builtin(registry: &mut CodecRegistry) {
    #[cfg(feature = "std")]
    { registry.register_reader(Box::new(StdImageReader)); registry.register_writer(Box::new(StdImageWriter)); }
    #[cfg(feature = "raw")]
    { registry.register_reader(Box::new(LibRawReader)); }
    #[cfg(feature = "jxl")]
    { registry.register_reader(Box::new(JxlReader)); registry.register_writer(Box::new(JxlWriter)); }
    #[cfg(feature = "avif")]
    { registry.register_reader(Box::new(AvifReader)); registry.register_writer(Box::new(AvifWriter)); }
    #[cfg(feature = "heif")]
    { registry.register_reader(Box::new(HeifReader)); registry.register_writer(Box::new(HeifWriter)); }
}
// reader/writer 具体类型名以 imgcore-io/src/readers|writers/ 实际模块为准，逐个核对注册
```

**测试（`codec_roundtrip.rs`）**：
1. 程序生成真实图片（JPEG/PNG/TIFF/WebP，1920×1080 渐变）→ `registry.read` → 断言格式名/宽高 → `registry.write` 到另一路径 → 再 `read` → 断言像素与元数据一致（f32 容差）
2. `format_name()` 完整性：注册后 readers 表含 `standard`/`raw`/`jxl`/`avif`/`heif`（feature 门控下）
3. JXL/AVIF/HEIF：如 `imgcore-test-utils` 无 fixture，标记 `#[ignore]` 并记录为已声明缺口（E2E 不覆盖）；RAW 同样处理

**验收**：回环测试全过；`AppStateHandle` 启动后 `registry.read` 对 JPEG/PNG 返回成功（不再 `Unsupported`）。

## 7. 任务 T2：图恢复 + pipeline/preview 真实执行

**文件**：
- Create: `crates/imgcore-tasks/src/execution.rs`（`build_graph_from_persisted` + `GraphBuildError`）
- Modify: `crates/imgcore-tasks/src/lib.rs`（导出）
- Modify: `crates/imgcore-tui/src/commands/pipeline.rs`（execute/status/logs）
- Modify: `crates/imgcore-tui/src/commands/preview.rs`（preview_request）
- Modify: `crates/imgcore-tui/src/state.rs`（+ `op_registry: Arc<OpRegistry>`、+ `pipeline_state: Arc<RwLock<PipelineRunState>>`）
- Modify: `crates/imgcore-tui/src/error.rs`（+ 错误码，见第 15 节）
- Test: `crates/imgcore-tasks/tests/execution_test.rs`（新）、`crates/imgcore-tui/tests/pipeline_execute_test.rs`（新）

**接口定义**：

```rust
// imgcore-tasks/src/execution.rs
#[derive(Debug, thiserror::Error)]
pub enum GraphBuildError {
    #[error("operator {0} not found in registry")]
    OperatorNotFound(String),
    #[error("edge {src} -> {dst} references missing node")]
    MissingEdgeNode { src: uuid::Uuid, dst: uuid::Uuid },
    #[error("parameter validation failed for {node}: {0}")]
    ParamError(String, String),
}

/// 由持久化图恢复可执行 Graph（pipeline 与 batch 共用，DRY）。
/// `input` 为解码后的活动图片（f32 域）；注入 MemoryInput/MemoryOutput 当图缺 input/output。
pub fn build_graph_from_persisted(
    persisted: &PersistedGraph,
    input: SharedImage,           // Arc<ImageF32>
    op_registry: &OpRegistry,
) -> Result<Graph, GraphBuildError>

// AppStateHandle 新增字段
pub op_registry: Arc<OpRegistry>,          // AppStateHandle::new 内 register_all + 兼容映射注册
pub pipeline_state: Arc<RwLock<PipelineRunState>>,

pub struct PipelineRunState {
    pub state: String,                     // "idle" | "running" | "done" | "error"
    pub execution_id: Option<Uuid>,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    pub error_summary: Option<String>,
}
```

**兼容映射注册**（T0 的旧数据兼容在执行层落地）：

```rust
// op_registry 构建时追加（仅 4 个有真实对应的旧 id）
registry.register(Box::new(Exposure::new("builtin:exposure")), desc.clone_from(image.exposure));
// 实现方式：clone_box 复用同一算子实例注册别名；具体以计划阶段 OpRegistry API 为准
```

**pipeline_execute 行为（步骤级，替换 `pipeline.rs:357-380`）**：

```
1. state = wrapper.0.state.read()；active_pipeline 为 None → Err(graph_empty)
2. 活动文件：useAppStore.activeFileId 对应 file（file 不在 library → Err(file_not_found)）
   （无活动文件 → Err(file_not_found, "no active file")——不静默降级）
3. registry.read(path) → decode 失败 → Err(decode_error) + error 日志
4. build_graph_from_persisted → 失败 → Err(operator_not_found / graph_build_error)
5. *pipeline_state.write() = running（记录 execution_id/started_at）
6. tokio::spawn 后台执行（避免阻塞命令通道）：
   a. evaluate_graph(&mut graph)
   b. MemoryOutput 取结果 → PNG 编码（StdImageWriter）→ app_data_dir()/render_cache/<execution_id>.png
   c. 事件 preview_updated{status:"ok", image_url:"asset://<abs path>"}
   d. *pipeline_state.write() = done（finished_at/execution_time_ms）
   e. 失败：事件 preview_updated{status:"error"} + error_summary + error 日志
7. 返回 { execution_id }
```

**pipeline_status**：从 `pipeline_state` 读取真实值；无 active_pipeline 时 node_count/edge_count 为 0（其余字段照实）。

**pipeline_logs(max_count)**：从日志环按当前 `execution_id` 过滤，`max_count` 截断，时间倒序。

**preview_request（替换 `preview.rs:28-76`）**：与 pipeline_execute 相同执行路径（图恢复 + evaluate + 渲染缓存），`render_id` 作为 execution_id；事件携带真实 `image_url`。

**单元测试**：
1. **数学精确断言（f32 域，G6）**：构造 64×64 全灰 0.5 图像 → graph = [MemoryInput → Exposure(+1.0EV) → MemoryOutput] → evaluate → 断言输出像素 ≈ 0.5×2（|pixel - 1.0| < 1e-4）
2. 图恢复全矩阵：enabled=false 跳过（记 node_skipped 日志）、边引用缺失节点 → MissingEdgeNode、无 input 注入 MemoryInput、无 output 注入 MemoryOutput、参数应用（params_applied 日志）
3. `operator_not_found`：未注册 id → Err
4. 兼容映射：`builtin:exposure` 的 PersistedNode 可执行成功
5. 状态机：execute 后 pipeline_state 经 running → done，execution_time_ms > 0

## 8. 任务 T3：前后端双日志体系

**文件**：
- Create: `crates/imgcore-tui/src/log_buffer.rs`（RingBuffer + tracing Layer）
- Modify: `crates/imgcore-tui/src/logging.rs`（安装自定义 layer）
- Modify: `crates/imgcore-tui/src/commands/system.rs`（`recent_logs` 从环读）
- Modify: `crates/imgcore-tui/src/commands/pipeline.rs`（`pipeline_logs` 从环读）
- Modify: `crates/imgcore-io/src/readers|writers/*.rs`（decode_done/encode_done tracing）
- Modify: `crates/imgcore-dag/src/executor.rs`（evaluate_start/done/layer_done tracing）
- Modify: `crates/imgcore-ops-builtin/src/ops/*.rs`（op_process tracing，每算子 process 入口）
- Create: `frontend/src/types/log.ts`（统一 LogEntry TS 类型）
- Create: `frontend/src/stores/useLogStore.ts`（第 9 store + `window.__E2E_LOG_STREAM`）
- Modify: `frontend/src/api/events.ts`（log_entry 接入 + log_error 接入）
- Modify: `frontend/src/api/client.ts`（invoke 记录）
- Modify: `frontend/src/components/batch/BatchLog.tsx` → `frontend/src/components/log/LogView.tsx`（升级：warn/source 筛选 + log-entry DOM）
- Modify: `frontend/src/stores/useBatchStore.ts`（TimelineEntry 迁移到 types/log.ts）
- Test: `crates/imgcore-tui/tests/log_buffer_test.rs`（新）、`frontend/src/__tests__/stores/useLogStore.test.ts`（新）、`frontend/src/__tests__/components/LogView.test.tsx`（新）

**接口定义（Rust）**：

```rust
// imgcore-tui/src/log_buffer.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum LogLevel { Info, Success, Warn, Error }

#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub ts: i64,                          // epoch ms
    pub level: LogLevel,
    pub code: String,                     // decode_done / graph_build / op_process / degraded ...
    pub message: String,
    pub batch_id: Option<Uuid>,
    pub file_id: Option<Uuid>,
    pub execution_id: Option<Uuid>,
    pub node_id: Option<Uuid>,
    pub duration_ms: Option<u64>,
}

pub struct LogBuffer { /* RingBuffer<LogEntry>, capacity 512 */ }
impl LogBuffer {
    pub fn new(capacity: usize) -> Self;
    pub fn push(&self, entry: LogEntry) -> usize;      // 返回写入后条目数（触发事件用）
    pub fn recent(&self, max: usize) -> Vec<LogEntry>; // 时间倒序
    pub fn by_execution(&self, execution_id: Uuid, max: usize) -> Vec<LogEntry>;
    pub fn has_code(&self, code: &str) -> bool;
    pub fn snapshot(&self) -> Vec<LogEntry>;           // 全量（测试用）
}

// logging.rs：与现有 fmt/json 输出并存的第二个 layer
// struct LogBridgeLayer { buffer: Arc<LogBuffer>, app: AppHandle }  // app 用于 emit log_entry
// impl<S> Layer<S> for LogBridgeLayer（过滤 target 含 imgcore*，提取 fields：code/level/message/ids/duration）
// 说明：app handle 在 layer 构建时不可得（init_logging 早于 Builder）——
//       实现为 buffer 层 + 独立 tokio 任务轮询 buffer 新条目并 emit 事件（或 tauri setup 后注册 bridge）
//       具体机制以计划阶段实现为准，契约是：日志环每写入一条，前端可收到 log_entry 事件
```

**日志点字段表（全量，代码级）**：

| code | level | 位置 | 字段 |
|------|-------|------|------|
| `decode_start` | Info | imgcore-io reader `read()` 入口 | file_id, path |
| `decode_done` | Info | reader `read()` 成功返回前 | file_id, `library`(实际库名), `format`, width, height, duration_ms |
| `decode_error` | Error | reader `read()` 错误 | file_id, format, error |
| `encode_start` | Info | writer `write()` 入口 | execution_id/file_id, path |
| `encode_done` | Info | writer `write()` 成功 | execution_id/file_id, `library`, format, bytes, duration_ms |
| `encode_error` | Error | writer `write()` 错误 | execution_id/file_id, format, error |
| `graph_build` | Info | build_graph_from_persisted 完成 | execution_id, node_count, edge_count, injected_input, injected_output |
| `params_applied` | Info | set_params 成功 | node_id, op_id |
| `node_skipped` | Warn | enabled=false 跳过 | node_id, op_id |
| `evaluate_start` | Info | evaluate_graph 前 | execution_id, node_count |
| `layer_done` | Info | 每层完成 | execution_id, layer, duration_ms |
| `evaluate_done` | Info | evaluate_graph 成功 | execution_id, duration_ms |
| `evaluate_error` | Error | evaluate_graph 失败 | execution_id, error |
| `op_process` | Info | 每算子 process 入口（ops-builtin 各 ops） | node_id, op_id, duration_ms |
| `write_done` | Info | 渲染缓存/批输出写盘 | execution_id/file_id, path, bytes |
| `batch_started` | Info | BatchScheduler.run 入口 | batch_id, file_count, preset_id |
| `batch_completed` | Success | run 完成 | batch_id, success, failed, duration_ms |
| `batch_paused` / `batch_resumed` | Info | PauseToken 置位/复位 | batch_id |
| `batch_cancelled` | Warn | cancel 触发 | batch_id, done, total, cleaned_files |
| `batch_retried` | Info | retry 调度 | batch_id, file_count |
| `preset_saved` | Info | presets_save 持久化成功 | preset_id, name |
| `dialog_opened` | Info | files_open_dialog 成功 | file_count |
| `preview_rendered` | Info | 渲染缓存输出 | execution_id, image_url |
| `invoke_ok` / `invoke_error` | Info/Error | 前端 client.ts 每次 invoke | cmd, duration_ms（invoke_error + code） |
| `degraded` | **Warn** | 任何 fallback/占位路径被走到（本规格实施后预期永不出现；保留检测位） | 说明字段 |

**接口定义（TS）**：

```ts
// frontend/src/types/log.ts
export type LogLevel = 'info' | 'success' | 'warn' | 'error';
export interface LogEntry {
  ts: number; source: 'frontend' | 'backend'; level: LogLevel;
  code: string; message: string;
  batchId?: string; fileId?: string; executionId?: string; nodeId?: string;
  durationMs?: number;
}

// frontend/src/stores/useLogStore.ts
interface LogState {
  logs: LogEntry[];                          // 容量 1000 环形
  add: (e: Omit<LogEntry, 'ts' | 'source'> & { source?: 'frontend' }) => void;
  addMany: (entries: LogEntry[]) => void;
  clear: () => void;
  byCode: (code: string) => LogEntry[];
}
// store 实现内：每次变更同步维护 window.__E2E_LOG_STREAM（追加式）+
// dispatch CustomEvent('__E2E_LOG_EVENT', { detail: entry })（零渲染延迟通道）
```

**事件接入（`api/events.ts`）**：
- `log_entry`：`{ kind: 'log_entry', entry: LogEntry(backend) }` → `useLogStore.addMany`（kind 分发新增分支）
- `log_error`：现仅 console.error → 改为 `useLogStore.add({ source:'backend', level: severity==='fatal'?'error':'warn', code:'log_error', message: error })`

**前端写入点（client.ts 与 store actions）**：
- `client.ts invoke`：成功 `add({code:'invoke_ok', message: cmd})`；失败 `add({code:'invoke_error', message: cmd, ...})`
- `useBatchStore` 现有 `addLog` 调用点全部改为 `useLogStore.add`（迁移 TimelineEntry → LogEntry）

**LogView 组件**：数据源 `useLogStore.logs`；筛选：level（all/info/success/warn/error）+ source（all/frontend/backend）；每条渲染 `data-testid="log-entry"` + `data-code` + `data-level` + `data-source` 属性；`data-testid="log-level-filter"`/`log-source-filter` 保留兼容（原 BatchLog 的测试选择器）。

**单元测试**：
- log_buffer：push/recent 倒序/by_execution/has_code/容量溢出（512 截断）
- useLogStore：add/addMany/容量 1000 环形/`__E2E_LOG_STREAM` 同步（jsdom 断言 window 数组）
- LogView：筛选器（warn 项可见）、source 切换、DOM 属性渲染

## 9. 任务 T4：batch 全链路真实化

**文件**：
- Create: `crates/imgcore-tasks/src/pause.rs`（PauseToken）
- Modify: `crates/imgcore-tasks/src/batch.rs`（run 进度上报 + pause/resume + 取消清理 + 失败集）
- Modify: `crates/imgcore-tasks/src/task.rs`（apply_preset 用 build_graph_from_persisted）
- Modify: `crates/imgcore-tasks/src/lib.rs`（导出 PauseToken）
- Modify: `crates/imgcore-tui/src/commands/batch.rs`（status/retry/params 真实化）
- Modify: `crates/imgcore-tui/src/state.rs`（AppState.batch_history: `Vec<BatchRecord>`）
- Modify: `frontend/src/stores/useBatchStore.ts`（startBatchV2 preset_id 修正）
- Test: `crates/imgcore-tasks/tests/batch_real_test.rs`（新）、`crates/imgcore-tui/tests/batch_commands_test.rs`（新）

**接口定义**：

```rust
// imgcore-tasks/src/pause.rs
#[derive(Clone, Default)]
pub struct PauseToken(Arc<AtomicBool>);
impl PauseToken {
    pub fn new() -> Self;
    pub fn pause(&self);      // 置 true
    pub fn resume(&self);     // 置 false
    pub fn is_paused(&self) -> bool;
}

// imgcore-tasks/src/batch.rs（BatchScheduler 扩展）
pub struct BatchScheduler {
    pub registry: Arc<CodecRegistry>,
    pub cancel: CancelToken,
    pub pause: PauseToken,                       // 新增
    pub progress: ProgressChannel,               // 新增（替代 tui 侧独立订阅）
    pub on_event: Option<Arc<dyn Fn(BatchEvent) + Send + Sync>>, // 新增：日志/状态回调
}
pub enum BatchEvent {
    Progress(BatchProgress),
    Log(LogEntry),                                // 库层日志直接回调（供 tui 日志环 + 事件）
    FileDone { file_id: Uuid, ok: bool, error: Option<String>, output_path: Option<PathBuf> },
    Cancelled { cleaned: Vec<PathBuf> },
}

// run() 行为变更（每文件粒度）：
//   par_iter 每文件前：if pause.is_paused() { 自旋等待（Condvar 或短暂 sleep + 重查）}
//   if cancel.is_cancelled() → 记录并 break
//   每文件完成 → progress.send(BatchProgress{...}) + on_event(FileDone)
//   收集失败集 failed_files: Vec<(file_id, error)>
//   run 结束 → on_event(Log(batch_completed)) + 返回 BatchResult<FailedFiles>（新返回类型：
//     Ok(Vec<(Uuid, String)>) —— 失败文件集，供 retry；全成功则空 Vec）
// 取消清理：run 内记录 written_paths: Vec<PathBuf>；取消分支 → 删除这些文件 → on_event(Cancelled{cleaned})

// imgcore-tui/src/state.rs（AppState 新增）
pub struct BatchRecord {
    pub batch_id: Uuid,
    pub preset_id: Uuid,
    pub output_dir: PathBuf,
    pub file_ids: Vec<Uuid>,
    pub started_at: i64,
    pub state: String,                            // running/paused/completed/cancelled
    pub items: Vec<ItemRecord>,
}
pub struct ItemRecord {
    pub file_id: Uuid, pub file_name: String, pub status: String,
    pub error: Option<String>, pub output_path: Option<PathBuf>,
}
// AppState.batch_history: Vec<BatchRecord>（保留最近 10 条，超出丢弃最旧）
```

**batch_status（替换 `batch.rs:137-173`）**：读 batch_history 中匹配 batch_id（None → 最近一条）的记录 + 实时 ProgressChannel 最新值；`state` 反映真实（running/paused/completed/cancelled）；`items` 从 ItemRecord 逐文件填充；`stages`（decode→process→encode→write）由该 batch 日志推导（最近一次运行的阶段进度）。

**batch_retry（替换 `batch.rs:175-181`）**：
```
1. batch_history 查 batch_id → 不存在 → Err(batch_not_found)
2. 过滤指定 file_ids（默认全部 failed 项）→ 空 → Err(batch_retry_empty)
3. 受 retry_count 上限：ItemRecord 记录 retries: u32；达到上限 → Err(batch_retry_limit)
4. 用记录的 preset_id + output_dir 重新调度 → 新 batch_id 返回
5. on_event(Log(batch_retried))
```

**batch_start 契约**：
- 前端 `useBatchStore.ts:295` `batchApi.start(presetId, fileIds, params)`——调用方（BatchView 或 sendToBatch 流程）修正为传真实 `preset_id`（加载的 pipeline/preset 的 id）；无 preset 时后端 `preset_id == Uuid::nil()` 分支用 `active_pipeline` 构建 Preset（记录日志 `preset_derived`）
- 前端 BatchParams 类型与 `batch_params` 返回值对齐（`{ concurrency, retry_count, retry_delay_sec, on_error }`）

**BatchTask.apply_preset（替换 `task.rs:83-107`）**：
```
let mut graph = build_graph_from_persisted(&preset.graph, Arc::clone(image), op_registry)?;
execute_layer_parallel(&mut graph, &cancel)?;
// 输出 = sink 输出（graph 内注入/存在的 output 节点链末端结果）
// 实现细节：build 时确保末端 MemoryOutput；执行后取 last()
// 原 pass-through 分支删除（无任何回退路径——图空时 build 注入 MemoryInput+MemoryOutput，
// 输出=输入（等价于 pass-through 但路径真实：经过 input 节点与图求值）
```

**单元测试（`batch_real_test.rs`）**：
1. 进度序列：订阅 ProgressChannel → run(4 文件) → 断言收到 4 次 Progress 且 done 单调递增
2. pause/resume：2 文件（每文件耗时受控）→ 首文件后 pause → 断言 done 停滞 → resume → 完成
3. cancel 清理：run 中 cancel → 断言 written_paths 全被删除 + Cancelled{cleaned} 事件
4. retry：构造 1 失败文件 → retry → 成功 → batch_retried 日志
5. 数学验证：构造 8×8 图像 × 4 文件 → preset 含 exposure(+1.0) → 输出像素 ≈ 2×（f32 容差）→ 证明非 pass-through

## 10. 任务 T5：小型补全

| 命令 | 现状 | 接口变更 | 测试 |
|------|------|---------|------|
| `presets_save` | 内存 | + `dirty=true` + `wrapper.0.save().await`（同 pipeline 命令模式）；日志 `preset_saved` | 持久化回环：save → AppState 重建 load → preset 存在 |
| `system_info` | 硬编码 0 | `thumbnail_cache_count`（ThumbnailCache 新增 `len()` API）、`process_mb`（读 `/proc/self/status` VmRSS）、`preview_cache_mb`（render_cache 目录大小统计） | 导入 1 图 → info 数值 > 0 |
| `system_diagnostics` | 硬编码 0 | `dag_nodes/edges`（active_pipeline）、`loaded_plugins`（op_registry.list() 的 id 列表）、`recent_logs`（log_buffer.recent(50)）、`active_tasks`（pipeline_state == running ? 1 : 0） | 执行后 recent_logs 含 decode_done |
| `files_open_dialog` | not_implemented | + `tauri-plugin-dialog = "2"` 依赖；`app.dialog().file().blocking_pick_files()` → 选中文件 → `files_add` 内部逻辑复用（加入 library + 缩略图）→ 返回 `Vec<Uuid>`；日志 `dialog_opened` | 命令测试（mock dialog 插件较难——E2E 覆盖 CP11；单元层验证路径组装逻辑） |

**文件**：`presets.rs`、`system.rs`、`files.rs`、`state.rs`、`crates/imgcore-tui/Cargo.toml`、`crates/imgcore-thumb/src/lib.rs`（+len()）；测试 `crates/imgcore-tui/tests/misc_commands_test.rs`（新）。

## 11. 任务 T6：zip 完整软件包

**文件**：Create `scripts/package.sh`、Modify `Makefile.toml`

**`scripts/package.sh` 行为（步骤级）**：
```
1. VERSION=$(cargo metadata --format-version 1 --no-deps | grep -o '"version":"[^"]*"' | head -1 | cut -d'"' -f4)
   （与 release.sh 同一来源，单一真相）
2. ARCHIVE_DIR="release/imgcore-$VERSION-linux-x64"
3. cargo build --release -p imgcore-tui --features tauri-backend
   （前端资源已嵌入二进制，无需额外 dist 拷贝）
4. rm -rf "$ARCHIVE_DIR" && mkdir -p "$ARCHIVE_DIR/icons"
5. cp target/release/imgcore-tui "$ARCHIVE_DIR/imgcore"
   cp README.md LICENSE "$ARCHIVE_DIR/"
   cp crates/imgcore-tui/icons/icon.png "$ARCHIVE_DIR/icons/"
6. zip -r -9 "release/imgcore-$VERSION-linux-x64.zip" "$ARCHIVE_DIR"
7. 完整性校验：
   a. unzip -t "release/imgcore-$VERSION-linux-x64.zip"  （全项 OK）
   b. file "$ARCHIVE_DIR/imgcore"  （ELF 64-bit executable）
   c. test -x "$ARCHIVE_DIR/imgcore"
   d. 冒烟：运行级由 E2E global-setup 承担（解压启动 + tauri-driver 连接成功）
8. 输出摘要（路径/大小/SHA-256）
```

**Makefile.toml**：`[tasks.package]` description="Build release zip package"，dependencies=["build-release"]，command="bash" args=["-c", "scripts/package.sh"]。

**验收**：脚本幂等可重跑；zip 内容 4 文件/目录齐全；`unzip -t` 全过；E2E 基于该 zip 启动成功。

## 12. 任务 T7：E2E 测试基础设施

### 12.1 设计原则（对应四点要求）

| 要求 | 机制 |
|------|------|
| 可维护性 | `selectors.ts` 单点 + action 原语封装 + 版本对齐检查——UI 变更只改一层 |
| 可扩展性 | 新测试 = 组合原语；新功能 = 新增 action + 新 spec；监控插件化（BaseMonitor） |
| 任意测试序列 | 组合器：静态 / 受控随机（seed）/ 条件 / 循环 / 任意嵌套 |
| 实时异常检测 | M1-M9 监控每测试自动生效 + afterEach 全局 AND 断言 + `__E2E_LOG_STREAM` 零延迟通道 |

### 12.2 目录结构（最终形态）

```
frontend/e2e/
├── selectors.ts                # 全部 data-testid 常量（{view}-{element}-{state} 规范）
├── version.ts                  # 重构：compatibleApp + 自动计数
├── global-setup.ts             # zip 解压启动 + 版本检查 + fixture 校验 + 数据隔离
├── global-teardown.ts          # 已有（补证据归档）
├── playwright.config.ts        # 补 JSON reporter；workers:1 显式
├── fixtures/
│   ├── real/                   # gradient-1920x1080.{png,jpg,tiff,webp} + manifest.json
│   ├── generate-fixtures.mjs   # 幂等生成器
│   └── README.md
├── actions/                    # index.ts / files.ts / pipeline.ts / batch.ts / preset.ts / dialog.ts / asserts.ts
├── sequences/                  # composer.ts / presets.ts
├── monitors/                   # LogMonitor.ts / EventStallMonitor.ts / UnexpectedToastMonitor.ts / WatchdogFactory.ts
├── helpers/                    # app.ts（fixture 三件套）/ assertions.ts（补 expectNoLogEntry）/ env.ts
├── watchdog/                   # 已有 7 文件（零改动）
├── specs/                      # 13 现有（迁移）+ 3 新增（10/11/12）
└── docs/testing/e2e-guide.md   # 维护手册
```

### 12.3 操作原语清单（签名 + 内部自检）

| 文件 | 原语签名 | 内部自检（失败即抛带原语名错误） |
|------|---------|-------------------------------|
| files.ts | `selectFile(page, idx: number)` | filmstrip 选中态出现 |
| | `selectFiles(page, idxs: number[])` | multi-select-bar 可见 |
| | `importFiles(page, names: string[])` | image-card count == names.length |
| | `searchFiles(page, q: string)` | filter-search 值回读 |
| | `sortFiles(page, mode: 'name'\|'date'\|'size'\|'rating')` | 首卡片变化（或 sort-bar 状态） |
| pipeline.ts | `addNode(page, opId: string)` | dag-node count 增 1 |
| | `connectNodes(page, srcIdx, dstIdx)` | dag-edge 出现 |
| | `setParam(page, opId, key, value)` | 参数控件值回读 |
| | `executePipeline(page)` | pipelineState 到达 done（事件驱动，10s 超时） |
| | `toggleNode(page, idx)` / `duplicateNode(page, idx)` / `deleteNode(page, idx)` | 节点数相应变化 |
| batch.ts | `sendToBatch(page, count: number)` | batch-queue 项数 |
| | `startBatch(page)` / `pauseBatch` / `resumeBatch` / `cancelBatch` | 状态文本/按钮态 |
| | `retryBatch(page)` | queue 重入 |
| preset.ts | `savePreset(page, name: string)` / `loadPreset(page, name)` | 列表出现 / 图加载 |
| dialog.ts | `openFileDialog(page)` | dialog_opened 日志出现（通过 __E2E_LOG_STREAM） |
| asserts.ts | `expectLogChain(page, steps: {code, level}[])` | __E2E_LOG_STREAM 按序命中（顺序+内容） |
| | `expectNoLogEntry(page, code: string)` | 断言不存在 |
| | `expectFileExists(page, absPath)` / `expectFileDiffers(a, b)` | Node fs 断言 |

### 12.4 序列组合器（composer.ts 完整 API）

```ts
export interface Step { name: string; run: (page: Page) => Promise<void>; timeoutMs?: number; }
export async function runSequence(page: Page, steps: Step[], opts?: { label?: string }): Promise<void>;
export async function runRandomSequence(page: Page, opts: {
  seed: number; rounds: number; opPool: string[]; fileIndices: number[];
  pipelineSteps?: Step[]; batchSteps?: Step[]; label?: string;
}): Promise<void>;                       // mulberry32 PRNG，seed 固定可复现
export function when(pred: (page: Page) => Promise<boolean>, thenSteps: Step[], elseSteps?: Step[]): Step;
export function repeat(steps: Step[], times: number): Step;
// 失败上下文（runSequence 抛 SequenceError）：
//   { stepIndex, stepName, cause, logTail: LogEntry[], alerts: TerminateReason[] }
// 每步自动：M3 startStep/endStep（默认 15s）
```

**预置序列（presets.ts）**：`fullWorkflow`、`batchLifecycle`（第 12.7 节测试步骤展开）。

### 12.5 实时异常监控（M1-M9 完整规格）

| # | Monitor | 检测逻辑 | 触发 level | 配置 |
|---|---------|---------|-----------|------|
| M1 | ConsoleMonitor（已有） | console error / pageerror | ERROR | — |
| M2 | ProcessMonitor（已有） | 2s 心跳 evaluate 失败 | CRITICAL | — |
| M3 | TimeoutWatchdog（已有） | 步骤超时 15s / 测试兜底 60s | TIMEOUT | — |
| M4 | DOMMonitor（已有） | error-boundary / alertdialog / .error-message | WARN | — |
| M5 | LogKeywordMonitor（已有） | panic/unreachable/abort/OOM → CRITICAL；invoke failed/permission denied → ERROR；timed out → TIMEOUT | 按规则 | rules 可注入 |
| M6 | BehaviorMonitor（已有） | DOM 指纹 / 状态转换 / 元素响应 | ANOMALY | — |
| M7 | LogMonitor（新） | `page.evaluate` 轮询 `window.__E2E_LOG_STREAM`（300ms，游标增量）：level=error → ERROR；code=`degraded` → ANOMALY；指纹码累计计数 | ERROR/ANOMALY | — |
| M8 | EventStallMonitor（新） | 监听 batch_progress 事件流（__E2E_LOG_STREAM 中 batchId+done）：state=running 且 done 10s 未变 → 停滞（paused/cancelled 排除） | TIMEOUT | `{ stallMs?: number }`（默认 10_000） |
| M9 | UnexpectedToastMonitor（新） | MutationObserver 监听 `[data-testid="error-toast"]` 出现且未 `markExpectedToast()` → 告警 | ANOMALY | `markExpectedToast(page, testid)` 声明 |

**fixture 三件套（helpers/app.ts）**：
```
test.beforeEach：WatchdogFactory.arm(page)（M1-M9 全装配，WatchdogFactory 为新增装配函数，
                内部同现有 arm 逻辑 + 3 新 monitor）
test.afterEach 全局断言（AND）：
  - ConsoleMonitor.buffer 无 error 级
  - __E2E_LOG_STREAM 无 level=error（预期 error 测试除外，用 testInfo 标记跳过）
  - __E2E_LOG_STREAM 无 code='degraded'
  - M9 无未预期 toast
  - 无 M2/M8 触发、无未处理 pageerror
  - 任一命中 → 测试 FAIL（即使主体断言通过），附 TerminateReason 上下文
60s 测试级兜底强制终止（现有 app.ts 保留）
```

### 12.6 数据隔离与启动改造

**global-setup.ts 行为（步骤级）**：
```
1. ZIP="release/imgcore-<version>-linux-x64.zip"（version 从 e2e/version.ts 读取，重构后含 version 字段）
   ZIP 缺失 → execSync('bash scripts/package.sh')（自动构建）
2. 版本检查：解压后二进制启动（tauri-driver 连接成功后）→ 前端 ping 返回 version
   → 与 version.ts.compatibleApp（semver 范围，如 '>=0.1.0 <0.3.0'）比对 → 不匹配 → 明确报错退出
3. fixture 校验：fixtures/real/manifest.json 与磁盘比对（SHA-256）→ 缺失/不一致 → 运行 generate-fixtures.mjs → 再校验
4. 隔离准备：rm -rf .e2e-run/ && mkdir -p .e2e-run/data
5. 解压 zip → .e2e-run/app/
6. 启动 tauri-driver（--port 4444，15s 就绪轮询，现有逻辑保留）
7. 启动应用：cwd = .e2e-run/（state.json 隔离于此）+ env { TAURI_DRIVER_PORT, IMGCORE_LOG: 'debug',
   XDG_DATA_HOME: '.e2e-run/data' }（覆盖 Tauri app_data：render_cache 等隔离）→ 窗口可见
8. 写 .e2e-state.json（appPid/driverPid/zip 路径/解压目录/校验和）
```

**global-teardown**：保留 + 归档 `.e2e-run/data` 与 `IMGCORE_LOG` 输出到报告目录。

### 12.7 测试用例全清单（步骤级）

**现有 13 spec 迁移**：选择器全部改走 `selectors.ts` 常量；操作改走 actions；4 个空壳（05 category filter / 06 log level filter / 07 crop / 08 invoke recovery）补齐有效断言；fixture 路径全部指向 `fixtures/real/`；迁移后 `grep -rn "'\\[data-testid" specs/ | wc -l` 校验为 0。

**`10-backend-real.spec.ts`（静态序列，路径指纹全命中）**：
```
1. importFiles(['gradient-1920x1080.jpg','gradient-1920x1080.png','gradient-1920x1080.tiff','gradient-1920x1080.webp'])
   → 断言 FP1（4 条 invoke_ok(files_add) 于 __E2E_LOG_STREAM）
2. selectFile(0) → addNode('image.exposure') → addNode('image.contrast') → connectNodes(0,1)
   → setParam('image.exposure', 'exposure', 1.0)
   → 断言 FP2（invoke_ok(pipeline_add_node) ×2 + graph_build 日志节点数 2）
3. executePipeline() → 断言 FP3（invoke_ok(pipeline_execute) + preview_updated{ok}）
   → expectLogChain：decode_done → graph_build → params_applied → op_process×2 → evaluate_done
     → encode_done → write_done → preview_rendered（CP1-6 + CP12 无 degraded）
   → 断言 FP4（PreviewView img[src^="asset://"] naturalWidth > 0）
4. sendToBatch(4) → startBatch() → 断言 FP5（batch_start + batch_progress 事件序列）
   → 断言 CP7（batch_started → batch_completed 顺序）+ 每文件 CP1-6 复现 + 输出文件存在且 ≠ 原图字节
5. pauseBatch() → resumeBatch() → cancelBatch() → 断言 CP8 三事件 + 部分产物清理（输出目录文件数减少）
6. 重跑 → 构造失败（一个损坏文件混入）→ retryBatch() → 断言 CP9（batch_retried + 重调度成功）
7. savePreset('e2e-preset') → 重启应用（kill + global-setup 重新启动或进程内重载）
   → loadPreset 断言存在 → 断言 CP10（preset_saved + 重启后存在）
8. openFileDialog() → 断言 CP11（dialog_opened）
9. 最终 expectNoLogEntry('degraded')（CP12）
```

**`11-sequence.spec.ts`（动态序列）**：
```
runRandomSequence({ seed: 20260731, rounds: 3,
  opPool: ['image.exposure','image.contrast','image.levels','image.tone_curve'],
  fileIndices: [0,1,2],
  pipelineSteps: [selectFile(0), executePipeline, expectLogChain(CP1-6 骨架)],
  batchSteps: [sendToBatch(2), startBatch, waitBatchCompleted, expectLogChain(CP7)] })
每轮断言：指纹码（decode_done/op_process/evaluate_done/encode_done/write_done）全部出现 + 无 degraded
seed 固定 → 三轮序列 CI 可复现
```

**`12-watchdog-self.spec.ts`（监控自测）**：
```
1. page.evaluate 触发 console.error → 断言 M1 触发（watchdog.getDegradationAlerts 或捕获 terminate）
2. 注入 useLogStore.add({level:'error'}) → 断言 M7 触发（通过 __E2E_LOG_STREAM）
3. 注入停滞的 batch_progress 状态 → 断言 M8 触发
4. useToastStore.showToast（未标记）→ 断言 M9 触发
5. 注入 code='degraded' 日志 → 该测试自身预期被全局断言捕获 → test.fail() 声明（证明检测器工作）
```

### 12.8 失败归因分类器

失败报告顶部输出 `[CAUSE: ...]`：
- `Regression`：断言失败 / M1-M9 触发（产品问题）
- `TestMaintenance`：定位器超时（选择器未找到，提示"检查 selectors.ts / actions"）、fixture 缺失（提示运行 generate-fixtures）
- `Infrastructure`：tauri-driver 连接失败、zip 缺失、版本不匹配（提示运行 package.sh / 更新 version.ts）

### 12.9 版本对齐

- `version.ts` 重构：`{ major, minor, patch, compatibleApp: '>=0.1.0 <0.3.0', zipName: 'imgcore-<v>-linux-x64.zip' }`
- spec/test 计数删除（改为报告自动统计）；global-setup 版本检查逻辑见 12.6-2

### 12.10 维护手册（docs/testing/e2e-guide.md 内容清单）

1. 架构图 + 数据流（__E2E_LOG_STREAM 通路）
2. 新测试编写模板：复用/新增 action → 组合序列 → 监控自动覆盖 → 冒烟
3. 原语编写模板（三步骤 + 内部自检）
4. 监控扩展指南（BaseMonitor 接口 + 注册到 WatchdogFactory）
5. UI 变更维护流程：data-testid → selectors.ts；交互 → action；版本 → version.ts + fixtures
6. 故障排查：tauri-driver 连接失败 / zip 过期 / fixture 缺失 / 归因分类说明

## 13. 任务 T8：回归验证 + 文档

| 层 | 验证 | 门禁 |
|----|------|------|
| Rust | 现有 108 + 新增（T0-T5 全部测试文件） | `cargo test` 全过 |
| 前端 | 现有 vitest + 新增（useLogStore/LogView） | `npm test` 全过 |
| 质量门 | tsc --noEmit / clippy / eslint | `scripts/check.sh` 全绿 |
| 基准 | `cargo bench` 三组 + dag_eval_10_nodes 复跑 | 与基线无退化，结果写入 benchmarks.md |
| E2E | 13 迁移 + 3 新增，全部基于 zip 包 | `npm run test:e2e` 全过 |
| 文档 | `commands.md` 移除"后端限制"如实更新（op_id 变更 + log_entry 事件 + batch 真实行为）；`docs/dev/verification.md`（新：路径指纹清单全文）；`benchmarks.md`；`docs/testing/e2e-guide.md`；`docs/guide/faq.md` 受影响条目核对 | 人工核对 |

## 14. 路径指纹验证清单

**规则：AND——全部命中才 PASS，任一缺失 FAIL（输出缺失项清单）。** 证据源：`window.__E2E_LOG_STREAM`（实时）+ `system_diagnostics.recent_logs`（后端）+ 应用状态。

### 后端检测点（CP）

| CP | 路径点 | 证据（code + 第三方库输出） | 断言位置 |
|----|--------|------------------------------|---------|
| CP1 | 文件解码 | `decode_done` + `library`（libraw/image/jpegxl/ravif/libheif）+ format + 宽高 | 10-backend-real §3、11-sequence 每轮 |
| CP2 | 图构建 | `graph_build` + node_count/edge_count 匹配 UI | 10 §2-3 |
| CP3 | 算子执行 | `op_process` × 算子数 + op_id | 10 §3 |
| CP4 | 参数生效 | `params_applied` + 参数值 | 10 §3 |
| CP5 | 编码 | `encode_done` + library + 格式 + 字节数 | 10 §3/§4 |
| CP6 | 写盘 | `write_done` + 路径 + 字节数 + `expectFileExists` | 10 §3/§4 |
| CP7 | 调度状态机 | `batch_started` → `batch_completed` 顺序 | 10 §4 |
| CP8 | 暂停/恢复/取消 | `batch_paused` / `batch_resumed` / `batch_cancelled` + 产物清理断言 | 10 §5 |
| CP9 | 重试 | `batch_retried` + 重调度成功 | 10 §6 |
| CP10 | 持久化 | `preset_saved` + 重启后存在 | 10 §7 |
| CP11 | 打开对话框 | `dialog_opened` | 10 §8 |
| CP12 | 无降级 | 全流程无 `degraded` | 10 §9、11 每轮、全局 afterEach |

### 前端检测点（FP）

| FP | 路径点 | 证据 |
|----|--------|------|
| FP1 | 文件导入 | `invoke_ok(files_add)` × N |
| FP2 | 节点添加 | `invoke_ok(pipeline_add_node)` + graph_build 节点数一致 |
| FP3 | 执行触发 | `invoke_ok(pipeline_execute)` + `preview_updated{ok}` |
| FP4 | 预览显示 | `img[src^="asset://"]` naturalWidth > 0 |
| FP5 | batch 流程 | `invoke_ok(batch_start)` + batch_progress 事件序列 |
| FP6 | 日志可见 | LogView 中后端日志条目（含 library 名）DOM 可见 |

## 15. 错误码全表

**现有 19 个（保留，不动）**：`file_not_found` / `decode_error` / `invalid_rating` / `save_error` / `preset_not_found` / `node_not_found` / `no_active_pipeline` / `graph_empty` / `batch_error` / `render_not_found` / `internal_error` / `not_implemented` / `operator_not_found`（schema 命令已有）/ `invalid_edge` / `invalid_params` / `unsupported_format` / `cycle_detected` / `batch_not_found` / `file_already_exists`（以 error.rs 与 commands 实际使用为准，计划阶段核对完整清单）。

**本轮新增**：

| code | 触发 | message 示例 |
|------|------|-------------|
| `graph_build_error` | 图恢复失败（除 operator_not_found 外） | `graph build failed: {detail}` |
| `no_active_file` | pipeline_execute 无活动文件 | `no active file to execute` |
| `batch_retry_empty` | retry 无失败项 | `no failed items to retry` |
| `batch_retry_limit` | 达到 retry_count 上限 | `retry limit reached for {n} item(s)` |
| `batch_not_found` | batch_id 不在历史 | `batch {id} not found` |
| `preset_derived`（日志 code，非错误） | batch_start 用 active_pipeline 派生 preset | — |

## 16. 事件契约全表

**现有 6 种（保留）**：`batch_progress` / `preview_updated` / `thumbnail_ready` / `state_changed` / `settings_changed` / `log_error`。

**新增 1 种 + 2 种扩展**：

```ts
// 新增：log_entry（每写入日志环一条即推送）
interface LogEntryPayload { kind: 'log_entry'; entry: BackendLogEntry; }
// BackendLogEntry = LogEntry（source 恒为 'backend'，ts/level/code/message/ids/durationMs）

// 扩展：batch_progress 增加 logs 增量字段（自上次发送以来的新条目）
interface BatchProgressPayload {
  kind: 'batch_progress';
  batch_id: string;
  state: 'running' | 'paused' | 'completed' | 'cancelled';
  done: number; total: number; success: number; failed: number;
  current_file: string | null;
  stages: { name: string; state: string; progress: number }[];
  elapsed_sec: number; eta_sec: number | null;
  logs: BackendLogEntry[];        // 新增
}

// 扩展：preview_updated 增加 logs 增量
interface PreviewUpdatedPayload {
  kind: 'preview_updated';
  node_id: string; image_id: string;
  status: 'recomputing' | 'ok' | 'error';
  image_url?: string;             // 本轮起真实非空
  logs: BackendLogEntry[];        // 新增
}
```

**前端分发**：`api/events.ts` 增加 `log_entry` 分支 → `useLogStore.addMany`；`log_error` 分支改为接入 useLogStore（不再丢弃）。

## 17. 数据兼容与迁移

| 数据 | 兼容策略 |
|------|---------|
| 已存 preset/active_pipeline 中的 `builtin:*` op_id | 执行层兼容映射（T2 §6.4：exposure/tone_curve/raw_input/colorspace 4 个别名注册）；其余 → `operator_not_found`（明确报错，不静默跳过）；`operators_schema` 命令保留 2 个别名分支兼容 |
| `imgcore-state.json` 旧格式 | `format_version` 已存在（PERSISTENCE_FORMAT_VERSION=1），无 schema 变更，直接兼容 |
| 前端 `TimelineEntry` → `LogEntry` | useBatchStore.logs 类型替换；BatchLog → LogView 数据源迁移；组件测试同步更新 |
| E2E 旧 fixture 路径（`test-images/`） | 迁移到 `fixtures/real/`，spec 全部改引；`test-images/` 目录删除 |

## 18. 风险与缓解

| 风险 | 等级 | 缓解 |
|------|------|------|
| OpRegistry.get 返回 `&BoxedImageOp` 而非 clone | 中 | 执行前 `clone_box()` 快照（trait 已设计此用途，见 image_op.rs 注释）；兼容别名注册需多次 clone_box |
| tracing Layer 与 fmt/json 并存冲突 | 低 | 多 layer 组合（subscriber.with(layer1).with(layer2)）为 tracing_subscriber 标准用法；日志环 layer 独立实现 |
| AppHandle 在 logging::init_logging 时不可得（log_entry 事件需 app.emit） | 中 | log_buffer 独立于事件推送；事件推送由 tauri setup 后启动的桥接任务承担（轮询 buffer 新条目 emit），实现简单且解耦 |
| 大图（100MP）单文件批处理 > 10s stall 阈值 | 中 | EventStallMonitor 配置 `stallMs` 可调；E2E fixture 固定 1920×1080 规避 |
| tauri-plugin-dialog 在 E2E 环境打开真实系统对话框（阻塞） | 中 | E2E 中 openFileDialog 断言 `dialog_opened` 日志后立即取消（Esc），不完成真实选择；对话框打开状态由 M9 视为预期（markExpectedToast 同机制） |
| evaluate_graph 执行占用 tokio 工作线程 | 低 | 现有 BatchTask 已用 spawn_blocking + rayon；pipeline 执行同模式 |
| 前端 preset 保存流程传 nil preset_id | 低 | 后端 `Uuid::nil()` 分支派生 preset（第 17 节 preset_derived 日志），前端修正为先保存 preset 再传 id |

## 19. 验收标准（可度量）

```
□ 代码审查：pipeline_execute / preview_request / BatchTask.apply_preset 无 sleep mock、
  pass-through、stub 注释（grep 校验：'mock'/'placeholder'/'stub' 在改动文件中的残留为 0）
□ T0：operators_list 返回 10 个 image.* 算子；operators_schema 对 10 个全部返回 schema；
     一致性测试通过
□ T1：codec 回环测试（JPEG/PNG/TIFF/WebP）全过
□ T2：数学断言测试（exposure +1EV → 像素 ×2，f32 容差）通过
□ T4：batch 真实化测试（进度序列/pause-resume/cancel 清理/retry/数学验证）全过
□ CP1-12 × FP1-6 全命中（10-backend-real.spec.ts PASS）
□ 11-sequence.spec.ts 3 轮全命中 PASS
□ 12-watchdog-self.spec.ts 4 项触发断言 PASS
□ E2E 全套基于 zip 解压运行、窗口可见、无 degraded 日志
□ release/imgcore-<version>-linux-x64.zip：构建 + unzip -t + ELF 检查通过
□ 13 现有 spec 迁移完成（grep 裸选择器字符串 = 0）+ 4 空壳补齐
□ XDG_DATA_HOME + cwd 双隔离（测试不污染真实用户数据）
□ cargo test / npm test / check.sh 全绿
□ cargo bench 与基线无退化
□ 文档：commands.md 如实更新、verification.md、e2e-guide.md、benchmarks.md
□ system_geocode 保持 not_implemented 且文档明确标注（唯一允许降级项）
```

## 20. 工作量估算

| 任务 | 规模 | 核心产出 |
|------|------|---------|
| T0 算子目录统一 | 中 | operators_data 重写 + 一致性测试（含前端 schema 转换层） |
| T1 codec 注册 | 小 | register_all_builtin + 回环测试 |
| T2 图恢复 + 执行 | 大 | execution.rs + pipeline/preview 真实化 + 数学断言 |
| T3 日志体系 | 大 | log_buffer + tracing 点 + log_entry + useLogStore + LogView |
| T4 batch 真实化 | 大 | pause.rs + scheduler 扩展 + task.rs + 命令 + 测试 |
| T5 小型补全 | 小 | 5 命令 + 测试 |
| T6 zip 打包 | 小 | package.sh + Makefile |
| T7 E2E 基础设施 | 大 | 新架构 + 13 迁移 + 3 新 spec + fixtures + 监控 |
| T8 回归 + 文档 | 中 | 全量验证 + 4 文档 |

> 执行方式：subagent-driven（每任务测试先行、独立 review），计划阶段（writing-plans）细化为步骤级。
