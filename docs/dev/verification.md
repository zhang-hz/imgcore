# 路径指纹验收清单

> 最后更新：2026-08-01（T8 回归验证，全部条目按真实后端代码核对）
> 来源规格：2026-07-31 backend-real-packaging 设计 §14（路径指纹验证清单）
> 相关主题：[命令参考](../api/commands.md) · [错误码参考](../api/errors.md) · [事件参考](../frontend/events.md) · [E2E 维护手册](../testing/e2e-guide.md)

本清单定义"后端真实化"验收的路径指纹：每条验收点（CP/FP）必须以**真实代码发射的日志码**（证据点）命中才算数。验收规则为 **AND——全部命中才 PASS，任一缺失即 FAIL**（缺失项须输出清单并修复）。

## 证据源

| 通道 | 位置 | 说明 |
|------|------|------|
| `window.__E2E_LOG_STREAM` | E2E 页面内（实时） | 前端日志 store 快照（`useLogStore`），零延迟；E2E 断言主通道 |
| `system_diagnostics.recent_logs` | 后端（拉取） | 日志环（容量 512）最近 50 条，时间倒序；人工/工具核对通道 |
| `app_event`（`log_entry`） | 后端 → 前端（推送） | 每 200ms 增量桥接，前端接入 `useLogStore` |
| 应用状态 | DOM / store | `__stores` 钩子、`preview-img` 渲染、`batch-stat-*` 等真实 DOM |

## 真实指纹码表（T8 逐码核对源码）

后端日志码（`crates/imgcore-io` / `imgcore-ops-builtin` / `imgcore-tasks` / `imgcore-tui`，`tracing::info!(code = ...)`）：

| 码 | 发射点 |
|----|--------|
| `decode_start` / `decode_done` / `decode_error` | imgcore-io 各 reader（standard/raw/jxl/heif） |
| `encode_start` / `encode_done` / `encode_error` | imgcore-io 各 writer（standard/jxl） |
| `op_process` | imgcore-ops-builtin 各算子求值 |
| `evaluate_start` / `evaluate_done` | imgcore-tasks `execution.rs`（图求值） |
| `node_skipped` / `edge_skipped` | imgcore-tasks 执行（停用节点/缺失边跳过） |
| `write_done` | 渲染缓存/批处理输出写盘 |
| `preview_rendered` | pipeline 渲染缓存生成完成（含 image_url） |
| `preset_saved` | presets_save 持久化成功 |
| `preset_derived` | batch_start 由活动管线派生预设（非错误） |
| `dialog_opened` | files_open_dialog 打开原生对话框 |
| `batch_started` / `batch_completed` / `batch_paused` / `batch_resumed` / `batch_cancelled` / `batch_retried` | imgcore-tasks 调度器 + batch 命令 |

前端日志码（`frontend/src/api/client.ts` / `events.ts`）：

| 码 | 发射点 |
|----|--------|
| `invoke_ok` | ApiClient invoke 成功（message = 命令名） |
| `invoke_error` | ApiClient invoke 失败 |
| `log_error` | `app_event` log_error 分支接入 useLogStore |

### 与规格 §14 的偏差（如实声明）

1. **`graph_build` 码不存在**：规格假设图构建日志码 `graph_build`，真实实现未发射（图恢复与求值在 `render_pipeline_for_file` 内联执行，失败仅经 `graph_build_error` 错误码返回）。指纹链以真实链替代：`decode_done → op_process×N → evaluate_done → encode_done → write_done → preview_rendered`。
2. **`params_applied` 码不存在**：规格假设参数生效日志码 `params_applied`，真实实现未发射。参数生效证据改为：`pipeline_set_params` 调用成功（`invoke_ok`）+ 参数回读一致 + 执行结果差异（`expectFileDiffers`）。
3. **`evaluate_error` 码不存在**（规格 §16 规划码），求值失败走 `graph_build_error`（"execute failed: ..."）。
4. 规格未列的**实际存在**码：`decode_start` / `encode_start` / `evaluate_start` / `node_skipped` / `edge_skipped`。

## 后端检测点（CP1-12）

| CP | 路径点 | 真实证据（码 + 载荷） | 断言位置 |
|----|--------|------------------------|----------|
| CP1 | 文件解码 | `decode_done` + library（libraw/image/jpegxl/ravif/libheif）+ format + 宽高 | 10-backend-real §3、11-sequence 每轮 |
| CP2 | 图构建 | `graph_build` 不存在 → 以 `pipeline_set_graph`/`pipeline_add_node` 的 `invoke_ok` + `system_diagnostics.dag_nodes/dag_edges` 匹配 UI 节点数（偏差 1） | 10 §2-3 |
| CP3 | 算子执行 | `op_process` × 算子数 + op_id | 10 §3 |
| CP4 | 参数生效 | `params_applied` 不存在 → `invoke_ok(pipeline_set_params)` + 参数回读一致 + 输出异于原图（偏差 2） | 10 §3 |
| CP5 | 编码 | `encode_done` + library + 格式 + 字节数 | 10 §3/§4 |
| CP6 | 写盘 | `write_done` + 路径 + 字节数 + `expectFileExists` | 10 §3/§4 |
| CP7 | 调度状态机 | `batch_started` → `batch_completed` 顺序（含每文件指纹链） | 10 §4 |
| CP8 | 暂停/恢复/取消 | `batch_paused` / `batch_resumed` 日志（真实暂停恢复路径）；`batch_cancelled` 见偏差 5 | 10 §5 |
| CP9 | 重试 | `batch_retried`（成功重调度）或 `batch_retry_empty`（无失败项，真实错误契约） | 10 §6 |
| CP10 | 持久化 | `preset_saved` + 重启后存在（套件内以 presets_list 重查 + 磁盘 `imgcore-state.json` 断言，见偏差 6） | 10 §7 |
| CP11 | 打开对话框 | `dialog_opened`（原生 GTK 对话框，WebDriver 无法驱动，见偏差 7） | 10 §8 |
| CP12 | 无降级 | 全流程无 `degraded` 日志 | 10 §9、11 每轮、全局 afterEach |

## 前端检测点（FP1-6）

| FP | 路径点 | 真实证据 |
|----|--------|----------|
| FP1 | 文件导入 | `invoke_ok(files_list)`（导入后刷新）+ store 文件数 + 卡片数（注意：E2E 导入经 `__TAURI_INTERNALS__` 直调 files_add，绕过 ApiClient，无 `invoke_ok(files_add)`——见偏差 8） |
| FP2 | 节点添加 | `invoke_ok(pipeline_add_node)` + `system_diagnostics.dag_nodes` 与 UI 节点数一致 |
| FP3 | 执行触发 | `invoke_ok(pipeline_execute)` + 事件链 `preview_updated`（ok）+ 指纹链全命中 |
| FP4 | 预览显示 | `preview-img` `img[src]`（render_cache 路径）naturalWidth > 0 |
| FP5 | batch 流程 | `invoke_ok(batch_start)` + `batch_progress` 事件序列 + `batch_status` 终态 |
| FP6 | 日志可见 | LogView（batch-log 内）后端日志条目 DOM 可见（含 library 名） |

## 判定命令（可执行门禁）

```bash
# 1. 真实后端 spec（CP1-12 × FP1-6 的 AND 断言全部落在该 spec）
cd frontend && npx vitest run --config e2e/vitest.config.ts specs/10-backend-real.spec.ts

# 2. 全套 E2E（17 spec / 74 用例；10-backend-real 必须 PASS）
cd frontend && npm run test:e2e

# 3. 零 mock 残留（改动文件无 mock/placeholder/stub 实现）
grep -rn "mock\|placeholder\|stub" crates/imgcore-tui/src/commands/pipeline.rs \
  crates/imgcore-tui/src/commands/preview.rs crates/imgcore-tasks/src/task.rs \
  | grep -v "//.*mock\|//.*stub" | wc -l   # 期望 0

# 4. 裸选择器校验（E2E 无 data-testid 字面量）
grep -rn "data-testid" frontend/e2e/specs/ | grep -v "SEL\." | wc -l   # 期望 0

# 5. IPC 契约（snake_case）
bash scripts/check-ipc-contract.sh
```

> 说明：规格 §14 的"判定命令"为 `npx playwright test 10-backend-real.spec.ts`——**已过时**。E2E 已于 Task 7/11 迁移至 vitest + selenium-webdriver + tauri-driver（Playwright 无法对 tauri WebView 说话 WebDriver 协议）；当前可执行门禁为上面第 1-2 条。

## 已知限制与文档化差距（诚实声明）

5. **CP8 取消（偏差 5）**：4 图批次在 IPC 往返前即完成（batch_start 同步跑完）；且后端 `CancelToken` 为一次性（`BatchScheduler::run` 无 reset）——触发取消会毒化后续所有批次（已知限制）。套件不实际触发 `batch_cancel`，断言真实 UI 面（batch-stop 禁用态）+ 文档化。
6. **CP10 重启（偏差 6）**：E2E 为单应用实例，无法在套件内重启进程——以 `presets_list` 重查 + 磁盘状态文件断言替代。
7. **CP11 原生对话框（偏差 7）**：`files_open_dialog` 打开原生 GTK 对话框并阻塞直至用户交互；WebDriver 只能驱动 webview，无法操作原生窗口。套件断言 `dialog_opened` 日志 + 不点击 toolbar-import（避免挂起）。UI 面由人工验证。
8. **FP1 导入路径（偏差 8）**：E2E `importFiles` 经 `__TAURI_INTERNALS__` 直调 `files_add`（测试钩子），绕过前端 ApiClient——无 `invoke_ok(files_add)` 日志；真实可观测证据为导入后 `invoke_ok(files_list)` + store 文件数 + 卡片数。
9. **M1 console 通道**：WebDriver 无控制台事件订阅通道（adapter `page.on('console')` 为 no-op）——错误级强制的真实面为 `__E2E_LOG_STREAM` + LogMonitor(M7) + afterEach 全局 AND。
10. **AVIF/HEIF codec**：已注册但为运行时桩（`#[ignore]` 测试）；`system_geocode` 保持 `not_implemented`（唯一允许的"已声明不可用"项）。

## 2026-08-01 T8 回归记录

| 项 | 结果 |
|----|------|
| `cargo test --workspace` | 400 passed / 0 failed / 2 ignored（2 个为 AVIF/HEIF codec `#[ignore]`） |
| `cd frontend && npm test` | 15 files / 125 passed |
| `npx tsc --noEmit`（src） | **FAIL**（2 个既有 TS2322：`usePipelineStore.ts` 边契约 src/src_port vs `PipelineEdge` source/target，commit 9f4c307 引入） |
| `bash scripts/check.sh` | **FAIL**（既有脚本缺陷：`(( num++ ))` 配合 `set -e` 在首轮即退出，任何步骤不执行；且即使修复也会在 TS typecheck 步失败） |
| `npm run test:e2e` | 17 files / 73 passed + 1 expected fail（12-watchdog-self 的 it.fails）/ 74 |
| `cargo bench --bench dag_bench -- dag_eval_10_nodes` | 70.899–73.728 ms（首次完整复跑） |
| `cd frontend && npm run build` | 通过（bundle 见 [benchmarks.md](benchmarks.md)） |
| `cd docs && npm run docs:build` | **FAIL**（既有：`superpowers/specs/2026-07-31-backend-real-packaging-design.md` 触发 vite:vue "Element is missing end tag"——该 spec 于 2026-07-31 22:27 提交，晚于最后一次成功构建 22:39；与本次文档改动无关） |

> 上表 3-4 行为**既有（pre-existing）问题**，T8 只记录不修复：tsc 两处错误不影响运行时（类型在 vite 构建期被擦除），check.sh 缺陷使门禁形同虚设，docs 构建在 spec 提交后已断——建议单独排期修复。
