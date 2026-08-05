# 2026-08-02 审计修复实施计划（workflow + subagent 驱动）

> **执行方式**：本计划由 Workflow 工具 + subagent 驱动执行，禁止 inline 实现。
> 每个集群由独立 implementer subagent 实现 + 自测，controller 审查。subagent **不得**执行
> `git commit`/`git branch`（用户全局 CLAUDE.md 要求），只编辑工作树文件并汇报。
> 审计发现全文见 `docs/audit-2026-08-02-findings.json`（246 条，含 file:line、claim、failure_scenario、severity、verdict）。
> 审计报告见 `docs/audit-report-2026-08-02.md`（含 P0/P1/P2 修复路线图 §6 与根因模式 §4）。

**目标**：按软件开发流程系统性修复审计确认的 246 条发现。按严重度 P0（数据丢失/核心不可用）→ P1（功能错误）→ P2（质量/工具链）分阶段执行，每阶段附回归测试。

**技术栈**：Rust（tauri 2 / tokio / serde）、TypeScript（React 19 / Zustand / @tauri-apps/api v2）、vitest / playwright、GitHub Actions。

**验证前置**：`cargo test`（后端）、`npm test`/`npx vitest run`（前端单测）、`cargo build --features tauri-backend -p imgcore-tui`（tauri 编译）。e2e 需完整构建（package.sh）。

## 全局约束

- 不破坏既有契约（58 个已注册命令、`ApiResult`、`app_event` 单通道事件）。
- 前后端 IPC 契约：命令名统一下划线式（`files_list`），字段名遵循 `#[serde(rename_all = "camelCase")]` 声明的后端 DTO。
- `PersistedGraph` 必填 `format_version: u32`；PersistedEdge 用 `src`/`dst`（Uuid）而非 React Flow 的 source/target。
- 前端错误解析适配 Tauri v2 结构化错误。
- 修复必须附回归测试（后端集成测试 / 前端单测 / E2E 断言）。
- 注释语言与所在代码库一致（Rust 中文注释 / TS 中文注释按现有风格）。
- 不引入新的大型依赖；优先修复现有代码。
- 审计 `verdict: PLAUSIBLE` 的项：实现前先在目标文件确认证据，无法复现则标注并跳过（记入最终审查清单）。

---

## 阶段 P0：数据丢失与核心不可用

### 集群 P0-A：持久化接线 + 保存安全 + 设置合并（任务 1/2/5）
**文件**：`crates/imgcore-tui/src/main.rs`、`crates/imgcore-tui/src/state.rs`、`crates/imgcore-state/src/persist.rs`、`crates/imgcore-state/src/errors.rs`、`crates/imgcore-tui/src/commands/settings.rs`、`crates/imgcore-state/src/settings.rs`、`frontend/src/api/settings.ts`、`frontend/src/stores/useSettingsStore.ts`、`frontend/src/components/settings/SettingsDialog.tsx`、`frontend/src/App.tsx`
**审计发现**：F16(load 零调用)、F18(自动保存吞错)、F17/F23(save 无串行化/共享 tmp/符号链接)、F15(settings_set 整表替换)、F04/F02(loadSettings 零调用点)、F32(自动保存 30s>5s)
**验收标准**：
1. `main.rs` 启动调用 `AppStateHandle::load()`（已 inline 接线，验证 + 收尾）。
2. `state_test.rs` 四个测试全绿（含 restart-restores 回归）。
3. `Persister::save` 并发安全：内部串行化（async mutex 或 spawn 队列）、唯一 tmp 文件名（含进程/序号）、`rename` 原子替换。
4. 自动保存：失败记录错误日志且**不清 dirty**（保留重试）；间隔 5s；`dirty` 语义保留。
5. `settings_set` 合并写入而非整表替换：仅覆盖载荷中的字段，未出现的 v2 字段保留。
6. 前端接线 `loadSettings`（App 初始化序列加入），SettingsDialog 打开前加载真实配置。
**测试**：`cargo test -p imgcore-tui --test state_test`、新增 `persist` 并发/原子测试、settings 合并测试；前端单测。

### 集群 P0-B：导入双写链路（任务 3）
**文件**：`frontend/src/components/filmstrip/FilmstripToolbar.tsx`、`frontend/src/components/filmstrip/EmptyState.tsx`、`frontend/src/api/files.ts`、`frontend/src/stores/useAppStore.ts`、`crates/imgcore-tui/src/commands/files.rs`
**审计发现**：F05/F09/F14（files_open_dialog 后端已入库返回 UUID，前端当路径再调 files_add → 幽灵重复条目；multiple 参数被忽略；files_add 无存在性校验/去重）
**验收标准**：
1. `files_open_dialog` 声明并接受 `multiple` 参数，返回 `Vec<Uuid>`。
2. 前端 `openDialog` 后不再把返回值当路径二次 `addFilePaths`；改为直接刷新列表（或前端新增真实文件）。
3. `files_add` 对路径做存在性校验 + canonicalize + 按路径去重（同路径二次添加返回既有条目）。
4. `files_select` 每次点选不再无条件全量 save（仅 dirty 时）。
**测试**：后端 files_add 去重/存在性测试；前端导入流程单测。

### 集群 P0-C：saveGraph/savePipelineAs 序列化（任务 4）
**文件**：`frontend/src/stores/usePipelineStore.ts`、`frontend/src/types/pipeline.ts`
**审计发现**：F06/F11/F12（saveGraph/savePipelineAs 缺 `format_version`、发送 React Flow source/target 边，pipeline_set_graph 反序列化必失败）
**验收标准**：
1. 保存前构造 `PersistedGraph`：`format_version: 1`、节点 `{id, op_id, params, label, enabled, position}`、边 `{src, dst, src_port, dst_port}`（与 undo/redo 已修路径一致）。
2. `types/pipeline.ts` 类型与后端 PersistedGraph 对齐。
**测试**：前端单测：构造图 → toPersistedGraph 输出含 format_version/src/dst；若可行做往返断言。

### 集群 P0-D：批处理数据安全 + 参数贯通（任务 6/8）
**文件**：`crates/imgcore-tui/src/commands/batch.rs`、`crates/imgcore-tasks/src/batch.rs`、`crates/imgcore-state/src/batch.rs`、`frontend/src/api/batch.ts`、`frontend/src/stores/useBatchStore.ts`、`frontend/src/types/api.ts`
**审计发现**：F13/F17/F22/F23/F24/F32（取消删已完成输出与文档相反、并发批次共享 written、无 src≠dst 防护、四参数死参数、par_iter 无并发上限、PauseToken 不复位、cancel/pause/resume 忽略 batch_id、snake_case→camelCase）
**验收标准**：
1. 取消不清除已完成项的输出文件；`cleanup_written` 仅清理未完成项（或完全移除，按文档"已完成保留"）。
2. 批次隔离：written 列表与 cancel token 按批次实例持有，并发批次互不干扰；`batch_cancel/pause/resume` 尊重 batch_id（多调度器或记录级）。
3. `schedule_batch` src≠dst 防护：输出目录与源目录相同（或源在输出目录内）时拒绝并返回错误。
4. `BatchScheduler::run` 接收并应用 `BatchProcessParams`：并发上限（semaphore/自定义池）、retry_count、retry_delay_sec、on_error 策略。
5. PauseToken 批结束后复位（run 返回时 reset）。
6. 前端 batch 参数改 camelCase（retryCount/retryDelaySec/onError/outputDir）。
**测试**：tasks/batch.rs 并发/取消/暂停/重试测试；batch.rs 命令层参数贯通测试；前端 api 单测。

### 集群 P0-E：预览真取消 + 执行竞态（任务 7）
**文件**：`crates/imgcore-tui/src/commands/preview.rs`、`crates/imgcore-tui/src/commands/pipeline.rs`、`crates/imgcore-tasks/src/execution.rs`、`crates/imgcore-ops-sdk/src/context.rs`、`crates/imgcore-dag/src/graph.rs`
**审计发现**：F09/F10/F12/F16/F17（preview_cancel 只删状态表不停任务；完成无 execution_id 校验；pipeline_execute 无并发守卫互相覆写；preview_status 终态不可观测；取消后仍发 ok）
**验收标准**：
1. `CancelToken` 贯穿 preview/pipeline 渲染链：`preview_cancel` 置位取消令牌并让渲染任务感知（算子内检查 + 层边界检查），任务取消后不 emit 完成事件。
2. 完成回调校验 execution_id/render_id 与当前一致，过期结果不覆写状态、不 emit。
3. `pipeline_execute` 启动前检查 `state == running` 并拒绝并发（或 generation 校验）。
4. `preview_status` 终态可观测（done 条目保留一段时间而非立即删除）。
**测试**：并发/取消集成测试（起两个渲染，取消后断言无 ok 事件、状态不被覆盖）。

### 集群 P0-F：FileOutput 算子（任务 9）
**文件**：`crates/imgcore-ops-builtin/src/ops/output.rs`、`crates/imgcore-tasks/src/execution.rs`
**审计发现**：F20（FileOutput::process 恒 NotImplemented，含输出节点管线整图失败）
**验收标准**：
1. 实现 `FileOutput::process`：把输入图经注册表写盘到 `params["path"]`（或按输出节点语义），返回 `Ok`。
2. 或（若按架构该节点不允许入图）在 build 期拒绝并给出明确错误。
3. 依赖现有 writer 参数（quality 等）经 registry 传入。
**测试**：ops 测试：含输出节点管线执行成功且输出文件存在。

---

## 阶段 P1：功能错误

### 集群 P1-A：缩略图契约与性能（任务 10）
**文件**：`crates/imgcore-tui/src/commands/files.rs`、`frontend/src/api/files.ts`、`frontend/src/stores/useFilmstripStore.ts`、`frontend/src/components/filmstrip/ImageCard.tsx`、`crates/imgcore-thumb/src/generate.rs`、`crates/imgcore-thumb/src/cache.rs`
**审计发现**：F05/F06/F09/F32/F33（files_thumbnails 返回 Vec<SharedImage> 全像素 JSON vs 前端 {file_id,image_url}[]；缩略图恒空；IPC 传输巨大；逐文件全尺寸解码阻塞；缓存 budget 不约束总量）
**验收标准**：后端返回前端契约形状（file_id + 可直接用于 convertFileSrc 的路径/URL）；per-file 错误隔离；spawn_blocking 解码；缓存按 budget 逐出；前端正确消费。
**测试**：files_thumbnails 形状测试；缩略图生成测试。

### 集群 P1-B：批次 camelCase 契约（任务 11）——并入 P0-D

### 集群 P1-C：前端错误解析 v2（任务 12）
**文件**：`frontend/src/api/client.ts`
**审计发现**：F08（String(err) 不含 '{' 无法解析 v2 结构化错误 → [object Object]）
**验收标准**：解析 tauri v2 拒绝值（Object 或 JSON 字符串），提取 code/message；兼容 v1 字符串兜底。
**测试**：client 解析单测。

### 集群 P1-D：metadata/histogram 实装（任务 13）
**文件**：`crates/imgcore-tui/src/commands/files.rs`、`crates/imgcore-io/src/metadata/exif.rs`、`frontend/src/components/info/InfoPanel.tsx`、`frontend/src/components/info/HistogramView.tsx`
**审计发现**：F06/F09/F14/F27/F33（files_metadata 恒全 None；files_histogram 恒全零 stub；EXIF 读取器死代码）
**验收标准**：files_metadata 真实读 EXIF/图片尺寸；files_histogram 真实计算（支持 bins 参数）；前端正确消费。
**测试**：metadata/histogram 集成测试（用 sample.jpg fixture）。

### 集群 P1-E：前端 store/hooks 接线（任务 14）
**文件**：`frontend/src/App.tsx`、`frontend/src/stores/useAppStore.ts`、`frontend/src/stores/usePipelineStore.ts`、`frontend/src/stores/useSettingsStore.ts`、`frontend/src/stores/usePluginStore.ts`、`frontend/src/stores/useBatchStore.ts`、`frontend/src/components/filmstrip/ImageList.tsx`、`frontend/src/hooks/*`
**审计发现**：F01/F02/F05/F08/F15/F31（loadGraph/loadSettings/loadPipeline 零调用；removeFiles 幽灵选中；selectRange 不同步 activeFileId；setNodeParams 防抖跨节点合并；moveNode 无 undo；filterMode 死状态；isLoading 恒 false；preview_updated 无 file_id；断连重试不 loadFiles；死 hooks）
**验收标准**：App 初始化接线三 load；幽灵选中清理；selectRange 同步 activeFileId；防抖改逐节点队列/flush 全部；moveNode 入 undo + markDirty；ContextBar 过滤器与 ImageList 统一；isLoading 设值；preview_updated 按 file_id 关联；重试触发 loadFiles；死 hooks 接线或删除。
**测试**：前端 store 单测。

### 集群 P1-F：前端组件缺陷（任务 15）
**文件**：`frontend/src/components/panel/ControlPanel.tsx`、`frontend/src/components/panel/ContextBar.tsx`、`frontend/src/components/panel/ParamRow.tsx`、`frontend/src/components/widgets/CurveWidget.tsx`、`frontend/src/components/batch/BatchControls.tsx`、`frontend/src/components/batch/BatchProgress.tsx`、`frontend/src/components/preview/PreviewView.tsx`、`frontend/src/components/info/RatingEditor.tsx`、`frontend/src/components/info/InfoPanel.tsx`、`frontend/src/components/filmstrip/SortBar.tsx`、`frontend/src/components/filmstrip/FilmstripToolbar.tsx`、`frontend/src/components/filmstrip/ImageCard.tsx`、`frontend/src/components/pipeline/PipelineEditor.tsx`、`frontend/src/components/layout/StatusBar.tsx`、`frontend/src/components/settings/SettingsDialog.tsx`、`frontend/src/components/pipeline/DagEdge.tsx`、`frontend/src/routes/DevelopView.tsx`、`frontend/src/main.tsx`、`frontend/src/hooks/useTheme.ts`、`frontend/src/App.tsx`
**审计发现**：F01/F03/F04/F05/F07/F31（Override 模式全禁用死循环、覆盖键缺节点维度、CurveWidget LUT 形状错配 + dragIndex、BatchControls 假 Apply/死下拉、PreviewView 原图 URL 无路由 + 交互缺失、RatingEditor 吞错、BatchProgress processing 恒 0、SortBar type 无 case、PipelineEditor 选中丢失、ContextBar collapse 无 onClick、FilmstripToolbar importing 死 + sort 不切换、ParamRow tone curve 过滤、Ctrl+B/Ctrl+, 空 handler、主题死控件、StatusBar 硬编码、SettingsDialog 缺 10 字段、DagEdge computing 无数据源）
**验收标准**：覆盖模式可创建首个覆盖且按 (nodeId,imageId,key) 键控；CurveWidget 与后端 tone_curve LUT 双向转换正确 + dragIndex 按 id 跟踪；BatchControls 真实应用参数；PreviewView 原图走后端真实数据 + 滚轮缩放/中键平移/←→切图；RatingEditor 错误上报 + 色标反馈 + 状态同步；BatchProgress processing 按真实语义；SortBar type case 实现；PipelineEditor 保留 selected；collapse 接线；importing 真实状态 + sort 切换方向；tone curve 过滤移除/改为 schema 字段；Ctrl+B/Ctrl+, 接线；主题 useTheme 应用；StatusBar 真实数据；SettingsDialog 补齐字段；DagEdge 计算状态数据源。
**测试**：前端组件单测 + 交互断言。

### 集群 P1-G：后端算子正确性（任务 16）
**文件**：`crates/imgcore-ops-builtin/src/ops/*.rs`、`crates/imgcore-schema/src/builtin_schemas.rs`、`crates/imgcore-ops-sdk/src/*`、`crates/imgcore-dag/src/scheduler.rs`
**审计发现**：F19/F20/F33（contrast/levels SSE alpha 污染、tint/vibrance/angle 死参数、saturation 默认冲突、tone_curve 单元素 LUT、set_params 无 schema 校验、scheduler 缓存失效不传播、color_space/metadata pass-through、parallel 每节点新 CancelToken）
**验收标准**：SSE 与标量路径一致（alpha 不污染）；死参数生效；schema 校验在 set_params 强制执行；缓存失效沿依赖传播；color_space/metadata 实现或拒绝；取消令牌贯穿。
**测试**：算子像素级测试（含 SSE 一致性）、scheduler 失效测试。

### 集群 P1-H：核心库缺陷（任务 17）
**文件**：`crates/imgcore-color/src/interpolate.rs`、`crates/imgcore-color/src/transform.rs`、`crates/imgcore-gps/src/providers/*.rs`、`crates/imgcore-io/src/writers/standard.rs`、`crates/imgcore-io/src/format.rs`、`crates/imgcore-gps/src/coord.rs`、`crates/imgcore-thumb/src/generate.rs`、`crates/imgcore-tui/src/commands/files.rs`
**审计发现**：F21（tetrahedral 权重公式错、builtin_icc 忽略 tag、geocode 不查 status、writer 丢元数据、quality 截断、NEF/ARW 误判、dms 不校验、EXIF 方向未接入）
**验收标准**：逐项修复并配单元测试（公式正确性、status 检查、方向应用等）。
**测试**：各 crate 单测。

### 集群 P1-I：事件契约与日志（任务 18）
**文件**：`crates/imgcore-tui/src/main.rs`、`crates/imgcore-tui/src/state.rs`、`crates/imgcore-tui/src/events.rs`、`crates/imgcore-tui/src/log_buffer.rs`、`frontend/src/api/events.ts`、`frontend/src/stores/useBatchStore.ts`、`frontend/src/stores/useLogStore.ts`
**审计发现**：F08/F10/F16（batch_progress 载荷硬编码 stub 无终态、日志三通道重复投递、前端注册 4 个后端不发射事件、batch 进度桥 Lagged/Closed 永久退出、AppEvent 变体零构造）
**验收标准**：batch_progress 用 AppEvent::BatchProgress 真实构造（state/stages/elapsed/eta 真实，含 completed/cancelled 终态）；日志游标去重（统一单一投递源或前端按 seq 去重）；进度桥容错（Lagged 继续、记录错误日志）；删除或实装不发射事件分支。
**测试**：事件契约测试 + 前端去重单测。

---

## 阶段 P2：质量与工具链

### 集群 P2-A：E2E 假绿 + watchdog（任务 19）
**文件**：`frontend/e2e/**`、`frontend/e2e/specs/**`、`frontend/e2e/watchdog/**`、`frontend/e2e/monitors/**`、`frontend/e2e/global-setup.ts`、`frontend/e2e/global-teardown.ts`
**审计发现**：F25/F26（watchdog 四类监控 no-op、断言恒真/残留/顺序依赖、playwright-vitest 混用、M9 首条 toast 误杀、进程无就绪检查）
**验收标准**：监控真实接线；断言隔离（窗口化/清空）；spec 顺序独立；进程生命周期管理完整。
**测试**：12-watchdog-self 自测通过 + 全量 e2e 可重复绿。

### 集群 P2-B：CI/脚本（任务 20）
**文件**：`.github/workflows/*.yml`、`scripts/*.sh`、`Makefile.toml`、`frontend/package.json`
**审计发现**：F29/F30（ci-e2e 跑 0 测试、release.yml 无 CLI、release.sh 根包 feature、fuzz 缺依赖 + 只跑 9/12、sanitizers 缺 libraw/libheif、benchmark 无依赖、ci-linux 未启用 tauri-backend、check-ipc-contract 零调用）
**验收标准**：CI 真实可运行（构建 + 测试 + e2e）；脚本路径/feature 修正；check-ipc-contract 接入。
**测试**：本地跑通对应脚本。

### 集群 P2-C：死代码与依赖（任务 21）
**文件**：`frontend/src/hooks/*`、`frontend/src/stores/useOverrideStore.ts`、`frontend/src/stores/useBatchStore.ts`、`frontend/src/components/widgets/ColorWidget.tsx`、`frontend/src/components/widgets/FilePathWidget.tsx`、`frontend/src/utils/format.ts`、`frontend/package.json`、`crates/*/Cargo.toml`、`frontend/.gitignore`、`fuzz/Cargo.lock`、`docs/api/imgcore-api-reference.md`
**审计发现**：F02/F04/F08/F22/F30（死 hooks、Override V2 死代码、V2 logs 死状态、死组件、死 util、未用依赖、e2e-report 跟踪、lock 过期、文档过时）
**验收标准**：接线或删除；依赖清理；gitignore；文档对齐。

### 集群 P2-D：性能与资源（任务 22）
**文件**：`crates/imgcore-tasks/src/batch.rs`、`crates/imgcore-ops-builtin/src/ops/*.rs`、`crates/imgcore-tui/src/commands/preview.rs`、`crates/imgcore-tui/src/commands/files.rs`、`frontend/src/components/filmstrip/ImageList.tsx`、`crates/imgcore-thumb/src/cache.rs`、`crates/imgcore-tui/src/state.rs`
**审计发现**：F24（并发 OOM、深拷贝、预览无去重、缩略图阻塞、重试风暴、缓存预算、全量 save）
**验收标准**：并发受控、拷贝最小化、预览去重、重试受限、缓存逐出、save 增量。

---

## 执行顺序与依赖

P0 集群（A–F）→ P1 集群（A–I）→ P2 集群（A–D）。
- P0-A 先行（持久化是其余数据安全的基础）。
- P0-D 与 P1-B 合并为批处理全链路。
- 每个集群结束：controller 审查 diff + 测试结果；有 Critical/Important 缺陷则派发 fixer 子代理再审查。
- 最终整体 code review + 结果汇总到 `docs/audit-2026-08-02-fix-status.md`。
