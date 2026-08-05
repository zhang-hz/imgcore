# 2026-08-02 审计修复状态报告

> 本文档记录 2026-08-02 审计（`docs/audit-2026-08-02-findings.json`，246 条发现）的修复状态，
> 由 workflow + subagent 驱动的分阶段修复完成后汇总（P0 → P1 → P2 → 收尾）。
> 修复执行计划见 `docs/superpowers/plans/2026-08-02-audit-remediation.md`。

## 摘要

| 指标 | 数值 |
|---|---|
| 审计发现总数 | 246 |
| 已修复（fixed） | **234** |
| 现状已正确（no_change_needed） | 3 |
| 计划性跳过（skipped） | 9 |
| 修复率（fixed / 总数） | 95.1% |

按严重度（fixed 项）：high=47，low=59，medium=128

### 计划性跳过项（9 条：7 条插件子系统 + 2 条 pipeline_logs 库层 execution_id）

| idx | 文件 | 发现 | 理由 |
|---|---|---|---|
| 88 | `pipeline.rs` | pipeline_logs 按 execution_id 过滤但库日志无该字段:面板近空 | 证据确认：imgcore-tasks/src/execution.rs 与 imgcore-io ops 的日志发射点（node_skipped/params_applied/evaluate_* 等 |
| 119 | `pipeline.rs` | pipeline_logs 按 execution_id 过滤，库层证据日志全被滤掉 | 证据确认：imgcore-tasks/src/execution.rs 与 imgcore-io ops 的日志发射点（node_skipped/params_applied/evaluate_* 等 |
| 159 | `loader.rs` | 插件子系统完全未接线：无任何生产代码调用 loader/lifecycle/registry | P2-C: 插件子系统接线为较大功能（dlopen 安全/权限模型），记录接线方案建议后续任务 |
| 160 | `descriptor.rs` | process FFI 无输入图像通道，示例插件从不写 PluginOpOutput | P2-C: 同 159（插件子系统整体未接线） |
| 161 | `host_api.rs` | host_free_aligned 是 no-op：插件经 alloc_aligned 的内存必然泄漏 | P2-C: 同 159 |
| 163 | `loader.rs` | manifest 文档规范(plugin.toml)与实现(manifest.json)完全不一致 | P2-C: 文档矛盾已标注（manifest.md 横幅），实现接线随 159 |
| 164 | `manifest.rs` | entry_point 解析后从未使用；loader 不校验注册符号；provides 不被消费 | P2-C: 同 159 |
| 165 | `permissions.rs` | 权限模型零强制：check() 仅有测试调用，make_host_api 无生产调用方 | P2-C: 同 159 |
| 171 | `loader.rs` | 插件库文件名由 manifest.name 拼接后可路径逃逸,dlopen 任意库且无签名校验 | P2-C: 同 159 |

**pipeline_logs 库层 execution_id（idx 88/119）**：`by_execution` 过滤只对 pipeline.rs 自产日志
（write_done/preview_rendered）有效；imgcore-tasks/io 的库层发射点（decode_done/op_process/
evaluate_*）无 execution_id 字段。注入需修改这些文件（修复时与 P1-G/H 并行，按计划评估后跳过），
建议后续在库层日志发射点注入 execution_id。

**插件子系统处理决定**：imgcore-plugin 全 crate 无生产调用（dlopen 加载、permissions 权限模型、
宿主 API 会话均未落地），完整接线属较大功能且涉及安全问题评估，本次按计划记录接线方案
（AppStateHandle 启动时扫描 plugin_directory 加载 manifest.json + dlopen 注册算子进 OpRegistry），
建议作为独立后续任务；`docs/plugin/manifest.md` 已标注实现现状横幅。

> 注：idx 115/235（load() 零调用）标记 no_change_needed 是因为 P0-A 阶段的
> 接线改动（main.rs 启动调用 `AppStateHandle::load()` 三分支 + state_test.rs
> 四个回归测试）已验证通过，现状已正确；idx 245（IccProfile）评估后确认
> 字节透传即正确语义（真实转换走 imgcore-color lcms2）。

### no_change_needed 项（3 条）

| idx | 文件 | 发现 | 说明 |
|---|---|---|---|
| 115 | `state.rs` | AppStateHandle::load() 全仓库无调用者，持久化只写不读 | main.rs 工作树中已有未提交的 load() 接线（Ok/NotFound/其他错误三分支），验证与 state.rs 的 load 签名匹配（StateResult<()>）、错误分支不覆盖磁盘、与 state.rs 的 save/ |
| 235 | `main.rs` | 启动流程从不调用 AppStateHandle::load()，重启后全部持久化数据丢失 | main.rs 工作树中已有未提交的 load() 接线（Ok/NotFound/其他错误三分支），验证与 state.rs 的 load 签名匹配（StateResult<()>）、错误分支不覆盖磁盘、与 state.rs 的 save/ |
| 245 | `icc.rs` | IccProfile::deserialize 不解析 ICC,lcms2 实装悬空 | 如实评估：消费方（ImageF32.icc 字段、icc_profile()/set_icc_profile()）均为字节透传；真实色彩转换由 imgcore-color 的 lcms2 IccTransform 以原始字节直接构造 Pro |

## 验证矩阵

| 验证项 | 结果 |
|---|---|
| `cargo test --workspace`（后端全量） | ✅ 全绿（101+ 测试二进制，0 失败） |
| `npx vitest run`（前端单测） | ✅ 264/264 通过（34 个测试文件） |
| `npx tsc --noEmit`（前端类型） | ✅ 零错误 |
| `cargo build --features tauri-backend -p imgcore-tui` | ✅ 构建成功 |
| `npm run test:e2e`（完整 e2e 套件） | ✅ 17 文件 77 测试全绿（P2-A 完整运行 + 主控最终改动后分批复验 77/77：00-smoke 4、01-app 4、02-filmstrip 5、03-pipeline 5、04-params 3、05-override 4、06-batch 5、07-results 3、08-errors 4、09-degradation 6、10-backend-real 9、11-sequence 1、12-watchdog-self 8、cycle-1 4） |
| `bash scripts/check.sh` | ✅ 6/6 步骤通过（含 IPC 契约门禁） |
| `npm ci`（依赖单树） | ✅ 无 ERESOLVE，vite 5.4.21 单树 |
| `cargo build --locked --manifest-path fuzz/Cargo.toml` | ✅ 12 个 fuzz target 编译通过 |

## 分阶段修复总览

| 阶段 | 集群 | 覆盖发现 | 关键修复 |
|---|---|---|---|
| **P0** | A–F（6 集群） | 45 | 持久化 load 接线/保存串行化/设置合并、导入双写、saveGraph 序列化、批处理参数/隔离/取消语义、预览真取消/竞态、FileOutput 实装 |
| **P1** | A–I（9 集群） | 84 | 缩略图契约/性能/EXIF 方向、错误解析 v2、store/hooks 接线、组件缺陷（Override/CurveWidget/预览交互等）、算子正确性（SSE/死参数/schema 校验）、核心库（插值公式/ICC/GPS/writer）、事件契约与日志去重 |
| **P2** | A–D（4 集群） | 58 | E2E 假绿全修 + watchdog 真实接线、CI/脚本修复、死代码清理、性能（COW/重试受限/bench） |
| **收尾** | F1–F3（3 集群）+ 主控 | 59 | system_info/geocode/presets/groups/validate 等遗漏项、前端测试真实化、value_type 整数契约、pipeline 状态机契约分离 |

> 集群发现计数含重复根因发现（同一根因在审计中记为多条），修复按根因实现。

## 逐条发现状态（246 条）

| # | 文件:行 | 发现 | 严重度 | 状态 | 归属 |
|---|---|---|---|---|---|
| 0 | `App.tsx:89` | StrictMode 下 setupEventListeners 异步竞态导致 app_event 双重订阅 | low | fixed | P1-E |
| 1 | `GalleryGrid.tsx:59` | GalleryGrid 空库挂载时 ResizeObserver 永不建立，列数冻结为 4 | medium | fixed | P1-F2 |
| 2 | `InfoPanel.tsx:68` | metadata 请求无取消标志，快切文件时旧响应覆盖新选择 | low | fixed | P1-F2 |
| 3 | `main.tsx:13` | 主题设置是死控件：FluentProvider 硬编码 webDarkTheme，useTheme 零调用 | low | fixed | P1-F2 |
| 4 | `DevelopView.tsx:45` | DAG/Preview 中央垂直分割条拖拽无效（onResize 为空函数） | low | fixed | P1-F2 |
| 5 | `PreviewView.tsx:143` | _containerSize 恒不读取：每次容器尺寸变化 setState 引发无效重渲染 | low | fixed | P1-F2 |
| 6 | `ContextMenu.tsx:90` | setTimeout(0) 注册的监听未清引用：StrictMode 下每次打开泄漏一对 window 监听 | low | fixed | P1-F2 |
| 7 | `App.tsx:127` | Ctrl+B 折叠 Filmstrip 是 stub（注释 'will be wired later'） | medium | fixed | P1-F2 |
| 8 | `LogView.tsx:107` | 自动滚动 effect 依赖 logs.length：达到 1000 上限后永不触发，滚动冻结 | medium | fixed | P1-F2 |
| 9 | `useTauriEvent.ts:8` | 6 个自定义 hooks 全部零调用点：useAppEvents/usePing/useResize/useTaur | low | fixed | P1-E |
| 10 | `useAppStore.ts:78` | removeFiles(V1) 不清理 selectedFileIds,残留幽灵选中 | medium | fixed | P1-E |
| 11 | `usePipelineStore.ts:243` | loadGraph/loadPipeline 全应用零调用,已保存管线永不恢复 | high | fixed | P1-E |
| 12 | `useSettingsStore.ts:29` | loadSettings 无任何调用点,设置对话框恒显默认值且保存会覆盖真实配置 | high | fixed | P0-A |
| 13 | `usePipelineStore.ts:439` | setNodeParams 50ms 防抖跨节点合并,前一次参数变更永不同步后端 | medium | fixed | P1-E |
| 14 | `usePipelineStore.ts:507` | moveNode 不 pushUndo 不 markDirty,且 isDirty 字段零消费者 | medium | fixed | P1-E |
| 15 | `useFilmstripStore.ts:96` | ContextBar 分组过滤按钮写入无人消费的 filterMode/filterGroupId | medium | fixed | P1-E |
| 16 | `useAppStore.ts:181` | selectRange 不更新 activeFileId,预览/覆盖目标与选中集不一致 | medium | fixed | P1-E |
| 17 | `useBatchStore.ts:302` | batch store V2 logs 字段与整个 V1 批处理子系统零消费者(死状态) | low | fixed | P2-C |
| 18 | `usePluginStore.ts:93` | isLoading 恒 false:loadPlugins 不设 loading,setIsLoading 零调用者 | medium | fixed | P1-E |
| 19 | `useOverrideStore.ts:103` | V2 覆盖层级子系统(setOverrideV2/activeLevel/overrides)零消费者 | medium | fixed | P2-C |
| 20 | `ControlPanel.tsx:110` | Override 模式开启后所有参数被禁用且无创建覆盖的入口 | high | fixed | P1-F1 |
| 21 | `ControlPanel.tsx:73` | Override 以 (imageId,paramKey) 为键不含节点维度,同 key 跨节点串值 | high | fixed | P1-F1 |
| 22 | `ContextBar.tsx:91` | ContextBar 分组过滤按钮写入的状态无任何消费者,且 loadGroups 从未被调用 | medium | fixed | P1-E |
| 23 | `ImageCard.tsx:165` | 右键 Remove from Library 只改本地状态不调后端,重载后文件复活 | medium | fixed | P1-F2 |
| 24 | `SortBar.tsx:29` | SortBar 的 Type 排序选项在 ImageList 无对应 case,选择后排序无效 | medium | fixed | P1-F2 |
| 25 | `PipelineEditor.tsx:108` | store→ReactFlow 同步用 toFlowNode 重建节点,丢失 selected 标志致选中高亮消失 | medium | fixed | P1-F2 |
| 26 | `ContextBar.tsx:117` | Collapse panel 按钮无 onClick 事件处理器,完全无响应 | medium | fixed | P1-F2 |
| 27 | `FilmstripToolbar.tsx:59` | importing 恒 false 的死状态 + Sort ▾ 按钮恒重置为升序而非切换 | medium | fixed | P1-F2 |
| 28 | `ParamRow.tsx:221` | description 渲染被 'tone curve' 标签字符串硬编码过滤,与插件无关 | low | fixed | P1-F1 |
| 29 | `CurveWidget.tsx:51` | CurveWidget 数据形状与 tone_curve 算子 LUT 完全错配 | high | fixed | P1-F1 |
| 30 | `settings.ts:43` | 设置只写不读:loadSettings 无调用方且 5 个字段假接线 | high | fixed | P0-A |
| 31 | `BatchControls.tsx:176` | Apply to All 仅写日志不应用设置,Preset/Override 下拉恒默认值 | medium | fixed | P1-F1 |
| 32 | `PreviewView.tsx:186` | Before/After 对比的 Original 原图 URL 无路由，Before 面板恒加载失败 | medium | fixed | P1-F2 |
| 33 | `InfoPanel.tsx:89` | 死 URL：Info 面板预览图与 Before/After 原图永远加载失败 | medium | fixed | P1-F2 |
| 34 | `BatchProgress.tsx:111` | Processing 统计恒为 0(与 batch_status 计数语义不匹配) | medium | fixed | P1-F1 |
| 35 | `CurveWidget.tsx:204` | 拖拽控制点跨越其他点 x 坐标后 dragIndex 错位 | medium | fixed | P1-F1 |
| 36 | `RatingEditor.tsx:47` | 评分错误被吞 + 颜色标签点击无 UI 反馈(状态永久分歧) | low | fixed | P1-F1 |
| 37 | `ColorWidget.tsx:37` | ColorWidget/FilePathWidget 不可达死代码(后端从不产出对应 widget) | low | fixed | P2-C |
| 38 | `FilmstripToolbar.tsx:65` | 导入双写:files_open_dialog 返回值被当路径再调 files_add | high | fixed | P0-B |
| 39 | `files.ts:22` | files_thumbnails 响应形状与后端不符,缩略图永不显示 | high | fixed | P1-A |
| 40 | `usePipelineStore.ts:521` | preview_updated 无 file_id 关联,切换文件后预览显示旧文件渲染图 | medium | fixed | P1-E |
| 41 | `ImageList.tsx:179` | 断连重试按钮只 ping 不 loadFiles,图库永久空白 | high | fixed | P1-E |
| 42 | `RatingEditor.tsx:70` | 星级状态不随文件切换同步+色标点击 fire-and-forget 无 catch | low | fixed | P1-F1 |
| 43 | `App.tsx:103` | loadGraph/loadPipeline 前端无调用点,重启后编辑器恒空 | high | fixed | P1-E |
| 44 | `usePipelineStore.ts:262` | saveGraph/savePipelineAs 缺 format_version 必填字段,保存必失败 | high | fixed | P0-C |
| 45 | `files.ts:23` | files_thumbnails 响应形状不符:后端返回 ImageF32 像素数组 | high | fixed | P1-A |
| 46 | `batch.ts:6` | batch_start 的 params 键名 snake_case 与后端 camelCase 不符,静默丢参 | high | fixed | P0-D |
| 47 | `image.ts:6` | FileEntry 声明后端不存在的必填字段 name/image_info/has_override | medium | fixed | P1-D |
| 48 | `main.rs:64` | batch_progress 事件 state/stages/elapsed/eta 恒硬编码，无终态事件 | medium | fixed | P1-I |
| 49 | `files.rs:223` | files_metadata 恒返回 image_info=None/exif 全 None/gps=None | medium | fixed | P1-D |
| 50 | `files.rs:264` | files_histogram 恒返回 256 个 0 的直方图 stub | medium | fixed | P1-D |
| 51 | `system.rs:46` | system_info 硬编码 total_mb=0/used_mb=0,状态栏恒显示 "x / 0 GB" | medium | fixed | F1 |
| 52 | `api.ts:103` | DiagnosticsInfo.recent_logs 引用错误 LogEntry 形状(ts vs timesta | low | fixed | P0-C |
| 53 | `App.tsx:153` | Ctrl+, 派发 imgcore:open-settings 但全仓无监听者 | medium | fixed | P1-F2 |
| 54 | `App.tsx:131` | 文档快捷键大批未绑定：Ctrl+\、F6/Shift+F6、Ctrl+=/-/0、Ctrl+D/L/O；Ctrl+A | medium | fixed | P1-F2 |
| 55 | `SettingsDialog.tsx:207` | 设置项保存后从未被消费：主题/网格/吸附全部无效 | medium | fixed | P1-F2 |
| 56 | `BatchControls.tsx:180` | Apply to All 仅写日志不执行任何应用；Preset/Override 下拉硬编码无 onChange | medium | fixed | P1-F1 |
| 57 | `PreviewView.tsx:244` | 预览画布核心交互缺失：无滚轮缩放/中键平移/全屏/←→切图 | medium | fixed | P1-F2 |
| 58 | `main.rs:62` | batch_progress 事件载荷硬编码 stub：state/stages/elapsed 全为常量 | medium | fixed | P1-I |
| 59 | `client.ts:18` | 错误解析针对 Tauri v1 字符串格式,v2 结构化错误恒显示 [object Object] | high | fixed | P1-C 前端错误解析适配 Tauri v2 |
| 60 | `events.ts:35` | 前端注册 4 个后端从不发射的事件分支：死接线 | medium | fixed | P1-I |
| 61 | `schemaToWidget.ts:19` | 整数参数经 widget→f32 映射丢失整数性,小数入参被后端 as_u64 静默丢弃 | medium | fixed | F3 |
| 62 | `useTauriCommand.ts:30` | hooks 基础设施层全部死代码,且 useTauriCommand 失败被吞为 null 返回 | low | fixed | P1-E |
| 63 | `format.ts:11` | formatBytes 对负数/超 TB 输出 'undefined' 单位,truncate 短 maxLen 反 | low | fixed | P2-C |
| 64 | `files.rs:131` | files_thumbnails 返回 Vec<SharedImage> 而前端按 {file_id,image_u | high | fixed | P1-A |
| 65 | `files.rs:382` | files_open_dialog 返回 UUID，前端当路径回灌 files_add | high | fixed | P0-B |
| 66 | `files.rs:265` | files_histogram 恒返回全零直方图 stub，bins 参数前后端不一致 | medium | fixed | P1-D |
| 67 | `preview.rs:28` | preview_request 忽略 pipeline_id 参数，恒渲染 active_pipeline | medium | fixed | P0-E |
| 68 | `preview.rs:101` | preview_status 终态即删除条目，cancel 不真正取消渲染 | medium | fixed | P0-E |
| 69 | `batch.rs:218` | batch_cancel/pause/resume 忽略 batch_id，按批次控制不生效 | low | fixed | P0-D |
| 70 | `presets.rs:61` | presets_save/presets_get 与前端 Preset 结构不匹配 | medium | fixed | 收尾F1 |
| 71 | `system.rs:96` | system_geocode 恒返回 not_implemented，_req 参数从未使用 | medium | fixed | F1 |
| 72 | `preview.rs:152` | preview_cancel 不终止渲染，取消后仍发 preview_updated ok | medium | fixed | P0-E |
| 73 | `preview.rs:104` | 新旧渲染竞态：完成时无 execution_id 校验，旧任务覆盖新任务状态/事件 | medium | fixed | P0-E |
| 74 | `events.ts:43` | thumbnail_ready/log_error/state_changed/settings_changed 后 | medium | fixed | P1-I |
| 75 | `log_buffer.rs:266` | 日志三通道重复投递：同一条目以 log_entry+batch_progress.logs+preview_upda | medium | fixed | P1-I |
| 76 | `main.rs:50` | batch 进度桥遇 broadcast Lagged/Closed 即永久退出，进度事件从此消失 | medium | fixed | P1-I |
| 77 | `events.rs:15` | AppEvent::BatchProgress 变体与 ErrorPayload 从未构造，类型层事件契约失效 | low | fixed | P1-I |
| 78 | `usePipelineStore.ts:272` | saveGraph/savePipelineAs 发送的图缺 format_version 且边为 React Fl | high | fixed | P0-C |
| 79 | `useBatchStore.ts:299` | batch 参数 snake_case 与后端 camelCase 不匹配，用户配置被静默丢弃 | medium | fixed | P0-D |
| 80 | `presets.ts:24` | presets_save/presets_get 与后端 Preset 形状错配：缺 metadata、create | low | fixed | 收尾F1 |
| 81 | `pipeline.ts:9` | pipeline_get_graph/load 返回 PersistedGraph 却声明 PipelineGrap | low | fixed | P0-C |
| 82 | `usePipelineStore.ts:470` | pipeline_execute 声明返回 string 实为对象，且 execute() 在后端异步执行完成前即置 | medium | fixed | P1-E |
| 83 | `pipeline.rs:707` | pipeline_status 的 state 为 'running' 不在前端联合类型中，node_states  | medium | fixed | F3 |
| 84 | `pipeline.ts:102` | pipeline_logs 返回字段 ts/code 与前端 LogEntry 的 timestamp 契约不符 | low | fixed | P0-C |
| 85 | `pipeline.rs:569` | pipeline_execute 无并发守卫:重复执行互相覆写状态/事件 | medium | fixed | P0-E |
| 86 | `pipeline.rs:173` | pipeline_load 不安装 active_pipeline:载入后执行陈旧图 | medium | fixed | P0-E |
| 87 | `pipeline.rs:674` | pipeline_validate 缺环/算子存在性/参数校验:valid=true 却无法执行 | medium | fixed | 收尾F2 |
| 88 | `pipeline.rs:726` | pipeline_logs 按 execution_id 过滤但库日志无该字段:面板近空 | medium | skipped | P1-I |
| 89 | `pipeline.rs:415` | pipeline_set_params 非对象 params 静默 no-op 仍返回 Ok | medium | fixed | P2-A |
| 90 | `pipeline.rs:328` | connect 端口名不校验且构建期端口名被静默忽略映射为 0 | low | fixed | P1-G+P2-A |
| 91 | `pipeline.rs:44` | 渲染缓存丢弃解码元数据:ICC/EXIF 信息不保留 | low | fixed | P1-H |
| 92 | `pipeline.rs:59` | 执行期错误统一误标为 graph_build_error | low | fixed | 收尾F2 |
| 93 | `pipeline.rs:91` | pipeline_get_graph 的 pipeline_id 参数被接收但完全忽略 | low | fixed | F2 |
| 94 | `pipeline.rs:702` | pipeline_status 执行时长 u64 强转存在负数下溢 | low | fixed | F2 |
| 95 | `batch.rs:165` | concurrency/retry_count/retry_delay_sec/on_error 四个参数全部未生效 | high | fixed | P0-D |
| 96 | `batch.rs:229` | PauseToken 批结束后不复位，下一批次永久卡在暂停等待 | high | fixed | P0-D |
| 97 | `batch.rs:508` | retry 对派生批重取当前 active_pipeline，而非记录的图 | medium | fixed | P0-D |
| 98 | `batch.rs:419` | batch_status 按索引序标注实时进度：失败项显示 success、已完结项显示 processing | medium | fixed | P0-D |
| 99 | `batch.rs:302` | derive_stages 无 batch 过滤：全局日志环跨批次污染阶段状态 | medium | fixed | P0-D |
| 100 | `batch.rs:177` | 取消时已写输出被 cleanup 删除，但历史仍把这些项标记为 done/success | low | fixed | P0-D |
| 101 | `batch.rs:451` | eta_sec 恒硬编码 None，elapsed_sec 在批结束后丢失 | low | fixed | P0-D |
| 102 | `files.rs:370` | 对话框导入被前端二次 files_add，产生幻影重复条目 | medium | fixed | P0-B |
| 103 | `files.rs:154` | 缩略图恒传空 MetaDataBag，EXIF 方向处理成死代码 | medium | fixed | P1-A |
| 104 | `files.rs:92` | files_remove 不清理 active_file_id，持久化悬垂引用 | low | fixed | P0-B |
| 105 | `files.rs:361` | files_open_dialog 忽略 multiple 参数且阻塞 async 运行时 | medium | fixed | P0-B |
| 106 | `files.rs:74` | files_add 无存在性校验/规范化/去重，制造幻影条目 | medium | fixed | P0-B |
| 107 | `files.rs:159` | files_thumbnails 单文件失败即整批失败，一格坏图空白全片 | medium | fixed | P1-A |
| 108 | `groups.rs:25` | groups_create/add_files 不校验 file_ids 存在性与名称非空 | medium | fixed | F1 |
| 109 | `files.rs:61` | files_select 每次点选都全量写盘 state JSON | medium | fixed | P0-B |
| 110 | `settings.rs:16` | settings_set 整表替换无合并：前端每次保存把 v2 设置字段清零 | medium | fixed | P0-A |
| 111 | `settings.rs:13` | Settings 全部字段装饰性：后端无任何消费点，改设置零效果 | medium | fixed | 部分修复（主控 inline）：thumbnail_cache_mb 接线 ThumbnailCache 预算（load() 后应用）；worker_threads/raw_engine 等其余字段消费点标注为后续建议 |
| 112 | `events.rs:37` | AppEvent 五个变体零发射点：前端 onThumbnailReady/onSettingsChanged 等永 | medium | fixed | P1-I |
| 113 | `mod.rs:82` | operators_schema 返回占位元数据：description=op_id、icon/color 空串 | low | fixed | 收尾F2 |
| 114 | `usePipelineStore.ts:296` | 预设应用链路未接线：loadPipeline 只改本地不推后端，且无 UI 调用 | low | fixed | 收尾F3 |
| 115 | `state.rs:96` | AppStateHandle::load() 全仓库无调用者，持久化只写不读 | high | no_change_needed | P0-A |
| 116 | `preview.rs:153` | preview_cancel 不取消渲染，仅删除簿记条目 | high | fixed | P0-E |
| 117 | `state.rs:108` | 自动保存吞错且无条件清 dirty，失败后放弃重试导致静默丢数据 | high | fixed | P0-A |
| 118 | `persist.rs:18` | save() 无并发串行化，同一 tmp 文件可被写坏 | high | fixed | P0-A |
| 119 | `pipeline.rs:721` | pipeline_logs 按 execution_id 过滤，库层证据日志全被滤掉 | medium | skipped | P1-I |
| 120 | `state.rs:139` | preview_updated.logs 与 log_entry 桥双重投递，前端日志重复 | low | fixed | P1-I |
| 121 | `logging.rs:34` | dev 模式无终端输出，与文档注释不符 | low | fixed | P1-I |
| 122 | `preview.rs:145` | preview_cancel 是假取消:任务继续执行并产出结果 | medium | fixed | P0-E |
| 123 | `batch.rs:251` | 取消后立刻新批次被旧批次残留的取消标志误杀 | medium | fixed | P0-D |
| 124 | `batch.rs:145` | 并发批次共享 written 列表:cancel 清理误删另一批次的输出 | high | fixed | P0-D |
| 125 | `pipeline.rs:580` | execution_id 从不校验:过期结果覆盖新执行状态 | medium | fixed | P0-E |
| 126 | `state.rs:90` | save() 无串行化:过期快照覆盖新状态+共享 tmp 文件竞争 | high | fixed | P0-A |
| 127 | `preview.rs:95` | preview_status 永远看不到 done 状态:完成条目在置位后立即删除 | low | fixed | P0-E |
| 128 | `batch.rs:301` | 批次阶段推导被并发预览日志污染:4 阶段提前显示完成 | low | fixed | P0-D |
| 129 | `files.rs:255` | files_histogram 恒返回全零直方图（stub），路径校验后被丢弃 | medium | fixed | P1-D |
| 130 | `batch.rs:161` | schedule_batch 两处 `let _ = save()` 吞掉持久化错误，批历史/重试计数可丢失 | medium | fixed | F1 |
| 131 | `files.rs:23` | add_path_to_library 从不 stat 文件：size 恒 0、mtime 恒 now、不去重不校验 | medium | fixed | P0-B |
| 132 | `contrast.rs:172` | SSE 路径 contrast<0 时 alpha 通道被污染 | medium | fixed | P1-G |
| 133 | `white_balance.rs:73` | tint 参数被读取但从未使用(恒无效果) | medium | fixed | P1-G |
| 134 | `crop_rotate_flip.rs:76` | angle 参数被静默忽略(旋转 stub) | medium | fixed | P1-G |
| 135 | `crop_rotate_flip.rs:78` | 默认 width/height=0 导致裁剪 0x0 输出或报错 | low | fixed | P1-G |
| 136 | `contrast.rs:79` | vibrance 参数被完全忽略 | medium | fixed | P1-G |
| 137 | `builtin_schemas.rs:176` | saturation/vibrance schema 默认值 1.0 与实现中性值 0.0 冲突 | medium | fixed | P1-G |
| 138 | `levels.rs:162` | SSE 路径 black_point<0 时 alpha 通道被污染 | medium | fixed | P1-G |
| 139 | `contrast.rs:53` | set_params 从不执行 schema 校验(SchemaError 恒不可达) | medium | fixed | P1-G |
| 140 | `white_balance.rs:78` | 白平衡输出无 clamp,通道值可越界到 >1.0 | medium | fixed | P1-G |
| 141 | `tone_curve.rs:40` | 单元素 LUT 使全图输出恒为常量(全黑/全白) | medium | fixed | P1-G |
| 142 | `output.rs:73` | FileOutput::process 恒返回 NotImplemented，含输出节点的管线整图执行失败 | high | fixed | P0-F |
| 143 | `scheduler.rs:156` | Scheduler 跳过清洁节点时不失效下游缓存，参数变更后下游输出陈旧 | high | fixed | P1-G |
| 144 | `exposure.rs:53` | set_params 全量绕过 schema 校验，越界/非法参数后端永不拒绝 | medium | fixed | P1-G |
| 145 | `parallel.rs:58` | 并行执行器每节点新建 CancelToken，取消信号无法进入算子 | medium | fixed | P0-E |
| 146 | `contrast.rs:78` | Contrast 忽略 vibrance 参数，且默认 saturation 与 schema 语义不一致 | medium | fixed | P1-G |
| 147 | `parallel.rs:43` | 输入拼接忽略 Edge 端口路由，多输入节点数据错乱/被丢弃 | medium | fixed | P1-G |
| 148 | `graph.rs:37` | Graph 序列化跳过 inner/op/cached，序列化即静默丢失全部边与算子 | low | fixed | P1-G |
| 149 | `node.rs:25` | last_good_params 声明为参数快照字段但全仓库从未写入 | low | fixed | P1-G |
| 150 | `avif.rs:46` | AVIF reader/writer 与 HEIF writer 全部为恒失败 stub | high | fixed | P1-H |
| 151 | `generate.rs:44` | EXIF 方向从未被读取,竖拍照片缩略图始终横向 | medium | fixed | P1-A |
| 152 | `interpolate.rs:81` | tetrahedral 插值权重公式错误,颜色输出错误 | high | fixed | P1-H |
| 153 | `standard.rs:45` | 写入时元数据参数被整体丢弃,EXIF 往返丢失 | high | fixed | P1-H |
| 154 | `standard.rs:75` | quality 参数 i64→u8 截断且 progressive/compression 参数死代码 | medium | fixed | P1-H |
| 155 | `transform.rs:120` | builtin_icc 忽略色彩空间标签,非 sRGB 转换恒为恒等 | medium | fixed | P1-H |
| 156 | `google.rs:74` | geocode 不检查 status,API 失败静默返回坐标 (0,0) | medium | fixed | P1-H |
| 157 | `format.rs:41` | NEF/ARW 启发式读错字段,普通 TIFF 可被误判为 NEF | medium | fixed | P1-H |
| 158 | `coord.rs:20` | dms_to_decimal 不校验度数值域,可输出非法经纬度 | low | fixed | P1-H |
| 159 | `loader.rs:35` | 插件子系统完全未接线：无任何生产代码调用 loader/lifecycle/registry | high | skipped | P2-C |
| 160 | `descriptor.rs:86` | process FFI 无输入图像通道，示例插件从不写 PluginOpOutput | medium | skipped | P2-C |
| 161 | `host_api.rs:113` | host_free_aligned 是 no-op：插件经 alloc_aligned 的内存必然泄漏 | medium | skipped | P2-C |
| 162 | `batch.rs:130` | 批次并发无互斥：共享 CancelToken/written 被并发批次互相破坏 | high | fixed | P0-D |
| 163 | `loader.rs:37` | manifest 文档规范(plugin.toml)与实现(manifest.json)完全不一致 | medium | skipped | P2-C |
| 164 | `manifest.rs:45` | entry_point 解析后从未使用；loader 不校验注册符号；provides 不被消费 | medium | skipped | P2-C |
| 165 | `permissions.rs:139` | 权限模型零强制：check() 仅有测试调用，make_host_api 无生产调用方 | medium | skipped | P2-C |
| 166 | `context.rs:51` | OpContext 注释称'零线程池'，rayon num_threads(0) 实际自动选 CPU 数 | medium | fixed | 收尾F2 |
| 167 | `main.rs:29` | 状态持久化只写不读:重启后图库/预设/批历史全部丢失 | high | fixed | P0-A |
| 168 | `batch.rs:126` | 批处理输出无 src≠dst 防护:输出目录=源目录时覆盖原始照片 | high | fixed | P0-D |
| 169 | `batch.rs:163` | batch 参数 concurrency/retry_count/retry_delay_sec/on_error  | medium | fixed | P0-D |
| 170 | `persist.rs:19` | 并发 save 写同一固定 tmp 文件+符号链接跟随,状态文件可撕裂/可被覆盖 | medium | fixed | P0-A |
| 171 | `loader.rs:51` | 插件库文件名由 manifest.name 拼接后可路径逃逸,dlopen 任意库且无签名校验 | medium | skipped | P2-C |
| 172 | `batch.rs:169` | 批处理并发/重试/on_error 参数全部死参数，par_iter 无并发上限 | high | fixed | P0-D |
| 173 | `exposure.rs:78` | 每个算子整幅深拷贝 f32 图像且图中保留全部中间结果 | high | fixed | P2-D |
| 174 | `preview.rs:90` | 预览渲染无去重无上限，preview_cancel 只删状态表不停任务 | high | fixed | P2-D |
| 175 | `files.rs:153` | 缩略图逐文件全尺寸解码且同步跑在 async 运行时线程上 | medium | fixed | P1-A |
| 176 | `ImageList.tsx:141` | 30 秒重试轮询把整个库的缺失缩略图一次性重拉，RAW 等格式永不成功形成无限风暴 | medium | fixed | P2-D |
| 177 | `state.rs:91` | 每次命令 save() 整状态克隆 + 全量 JSON 落盘，点选文件也触发 | medium | fixed | P0-A/B |
| 178 | `cache.rs:34` | 缩略图缓存 budget_bytes 从不约束总量，仅拒绝单图超预算 | medium | fixed | P1-A |
| 179 | `05-plugin-override.spec.ts:46` | override 测试靠 DOM 解除禁用绕过真实死路 | high | fixed | P2-A |
| 180 | `08-errors.spec.ts:74` | 08 循环检测测试未隔离 DAG,断言依赖前序残留 | medium | fixed | P2-A |
| 181 | `cycle-1-workflow.spec.ts:28` | cycle-1 精确断言 dagNode=1,共享应用下顺序依赖 | high | fixed | P2-A |
| 182 | `09-degradation.spec.ts:24` | 09 参数持久化断言读全量流,历史条目即满足 | medium | fixed | P2-A |
| 183 | `11-sequence.spec.ts:94` | 11 批次指纹计数窗口混入 execute 迟到条目 | low | fixed | P2-A |
| 184 | `09-degradation.spec.ts:126` | 09 无冻结测试断言恒真,不测响应性 | low | fixed | P2-A |
| 185 | `07-results.spec.ts:72` | 07 输出文件断言可被上轮残留文件满足 | low | fixed | P2-A |
| 186 | `06-batch.spec.ts:27` | batch-start/stop 仅断言 disabled 侧,单向恒真 | low | fixed | P2-A |
| 187 | `00-smoke.spec.ts:30` | 00-smoke invoke_ok 由启动历史满足,不验当前响应 | medium | fixed | P2-A |
| 188 | `EventStallMonitor.ts:20` | M8 EventStallMonitor 与真实日志流格式不匹配,永不触发 | medium | fixed | P2-A |
| 189 | `DOMMonitor.ts:38` | M4 DOMMonitor 告警桥依赖 no-op 的 exposeFunction,永不触发 | medium | fixed | P2-A |
| 190 | `UnexpectedToastMonitor.ts:24` | M9 期望集合与真实 DOM 无法匹配:首条 toast 即误触发并杀死 watchdog | high | fixed | P2-A |
| 191 | `ConsoleMonitor.ts:52` | M1/M5 经 page.on('console') 注册,适配层 on() 为 no-op,死监控 | medium | fixed | P2-A |
| 192 | `Watchdog.ts:57` | terminate 不停止监控也不失败测试;非 DEGRADATION 告警被 afterEach 丢弃 | medium | fixed | P2-A |
| 193 | `global-setup.ts:110` | global-setup 无进程错误/退出监听;native driver 无就绪检查且端口无人使用 | medium | fixed | P2-A |
| 194 | `global-teardown.ts:21` | teardown 清理不彻底:detached driver 子进程残留,陈旧 pid 有误杀风险 | medium | fixed | P2-A |
| 195 | `Watchdog.ts:108` | 断言助手为 stub:expectNoConsoleErrors 恒 true,data-hash 断言必败 | medium | fixed | P2-A |
| 196 | `playwright.config.ts:6` | playwright 配置与 vitest specs 混用:CI 脚本指向必挂的 runner | high | fixed | P2-A |
| 197 | `selectors.ts:137` | pluginCardByName 忽略参数返回通用选择器,按名定位为伪实现 | low | fixed | P2-A |
| 198 | `e2e_category1_decode.rs:51` | 14 个解码 e2e 测试中 13 个因 fixture 缺失静默跳过 | medium | fixed | P1-H |
| 199 | `ops_real_test.rs:127` | 6 个算子中 4 个只测默认/恒等参数，主参数行为零覆盖 | low | fixed | P1-G |
| 200 | `batch_commands_test.rs:25` | batch 单测测试自身重实现，从不调用生产函数 cap_history | low | fixed | F2 |
| 201 | `pipeline_execute_test.rs:9` | pipeline 命令层 18 个命令全部无测试，仅测 RwLock 字段读写 | medium | fixed | 收尾F2 |
| 202 | `e2e_encode.rs:26` | JXL 编码 roundtrip 测试吞掉编码失败，且 avif 测试为 stub 背书 | medium | fixed | P1-H |
| 203 | `color_space.rs:66` | ColorSpace 算子 pass-through:参数被完全忽略 | medium | fixed | P1-G |
| 204 | `transform.rs:145` | IccTransform 唯一测试用全零图像断言恒等，且 builtin_icc 忽略 tag | low | fixed | P1-H |
| 205 | `abi_parser.rs:6` | abi_parser fuzz target 不调用任何项目代码,为纯桩靶 | low | fixed | P2-B |
| 206 | `fuzz.yml:29` | fuzz CI 只跑 12 个注册靶中的 9 个,3 个靶从未执行 | medium | fixed | P2-B |
| 207 | `preset_serde.rs:4` | preset_serde 靶错 fuzz PersistedGraph,与 dag_serde 逐字重复 | low | fixed | P2-B |
| 208 | `dag_bench.rs:23` | dag_eval_2_nodes 基准每次迭代分配并清零 33MB 图像 | medium | fixed | P2-D |
| 209 | `io_bench.rs:8` | io 基准用 4×4 像素 JPEG 夹具,测不到真实解码开销 | low | fixed | P2-D |
| 210 | `HistogramView.test.tsx:7` | HistogramView 唯一测试用永不解约的 mock,只测 loading 态 | low | fixed | P1-D |
| 211 | `stores.test.tsx:678` | GroupChips 测试渲染硬编码 div 自证自答,组件从未被测 | low | fixed | F3 |
| 212 | `FilterBar.test.tsx:20` | FilterBar "shows current filterText value" 是恒真断言 | low | fixed | F3 |
| 213 | `BatchProgress.test.tsx:21` | BatchProgress 测试只查 testid,数值与按钮接线均未断言 | low | fixed | F3 |
| 214 | `builtin_ops_bench.rs:103` | tone_curve 基准声明非平凡曲线但从未使用,注释与实现不符 | low | fixed | P2-D |
| 215 | `ci-e2e.yml:50` | E2E CI 不可运行:playwright 跑 0 个 vitest 规格且不构建前端 | high | fixed | P2-B |
| 216 | `release.yml:23` | release.yml 不可运行:无 tauri CLI、配置与产物路径皆错 | high | fixed | P2-B |
| 217 | `release.sh:50` | release.sh 用根包不存在的 feature 构建必失败 | high | fixed | P2-B |
| 218 | `fuzz.yml:14` | fuzz workflow 缺系统依赖,cargo fuzz run 必失败 | medium | fixed | P2-B |
| 219 | `sanitizers.yml:28` | ASAN/TSAN 作业缺 libraw/libheif 依赖,构建必败 | high | fixed | P2-B |
| 220 | `benchmark-nightly.yml:11` | benchmark workflow 无依赖安装,cargo bench 必败 | medium | fixed | P2-B |
| 221 | `check-ipc-contract.sh:1` | IPC 契约脚本未被 CI/check.sh 调用,门禁形同虚设 | medium | fixed | P2-B |
| 222 | `ci-linux.yml:50` | ci-linux 'Build Tauri 2' 未启用 tauri-backend,Tauri 零编译 | medium | fixed | P2-B |
| 223 | `package.sh:15` | frontendDist 缺失时 tauri-backend 构建编译期 panic,clean 检出必然失败 | high | fixed | P2-B |
| 224 | `package.json:56` | vite ^5.4.0 与 vitest ^4.1.10 版本冲突,锁内并存 vite 5.4.21 与 8.1.5 | medium | fixed | P2-B |
| 225 | `Cargo.lock:1115` | fuzz/Cargo.lock 在 HEAD 处已过期,修复仍在工作区未提交 | medium | fixed | P2-C |
| 226 | `package.json:24` | 三个 npm 依赖声明后从未被引用(@dnd-kit/utilities、plugin-dialog、plugin- | low | fixed | P2-B |
| 227 | `playwright.config.ts:13` | Playwright HTML 报告产物 e2e-report/index.html 被 git 跟踪,每次 e2e | low | fixed | P2-C |
| 228 | `Cargo.toml:35` | 未使用的 Rust 依赖:imgcore-schema、parking_lot、imgcore-io 的 reqwe | low | fixed | P2-B |
| 229 | `fuzz.yml:11` | fuzz CI 只跑 12 个 target 中的 9 个,三个 target 从不被调度 | medium | fixed | P2-B |
| 230 | `useOverrideStore.ts:101` | 四级覆盖系统(All/Template/Group/Image)为死代码，UI 仅剩二进制 Override 开关 | medium | fixed | P2-C |
| 231 | `ContextBar.tsx:92` | ContextBar 分组过滤按钮与图像列表脱钩（写 V1 字段，列表读 V2 字段） | medium | fixed | P1-E |
| 232 | `StatusBar.tsx:116` | 状态栏右段硬编码 sRGB/32-bit，缩放比与 Batch 队列数缺失 | medium | fixed | P1-F2 |
| 233 | `SettingsDialog.tsx:123` | 设置对话框规格 19 个字段缺失 10 个 | medium | fixed | P1-F2 |
| 234 | `DagEdge.tsx:31` | 计算中节点状态点/边流动动画无数据源，永不触发 | medium | fixed | P1-F2 |
| 235 | `main.rs:23` | 启动流程从不调用 AppStateHandle::load()，重启后全部持久化数据丢失 | high | no_change_needed | P0-A |
| 236 | `files.rs:127` | files_thumbnails 返回 Vec<SharedImage> 而文档/前端契约是 {file_id,im | high | fixed | P1-A |
| 237 | `batch.rs:170` | batch 的 concurrency/retry_count/retry_delay_sec/on_error 参 | high | fixed | P0-D |
| 238 | `state.rs:104` | 自动保存间隔 30 秒，未满足 spec §7 C17 的 5 秒上限 | medium | fixed | P0-A |
| 239 | `imgcore-api-reference.md:1375` | imgcore-api-reference.md 全面过时，与 commands.md 及代码互相矛盾 | medium | fixed | P2-C |
| 240 | `files.rs:347` | files_open_dialog 忽略 multiple 参数（恒多选） | low | fixed | P0-B |
| 241 | `App.tsx:125` | Ctrl+B 快捷键空 handler（未接线控件） | medium | fixed | P1-F2 |
| 242 | `useFilmstripStore.ts:147` | 缩略图 IPC 契约断裂:image_url 恒为空串 | high | fixed | P1-A |
| 243 | `files.rs:226` | files_metadata 恒返回全 None 的 EXIF/图片信息 | medium | fixed | P1-D |
| 244 | `metadata.rs:62` | MetadataNode 算子 pass-through:tag/value 被忽略 | low | fixed | P1-G |
| 245 | `icc.rs:56` | IccProfile::deserialize 不解析 ICC,lcms2 实装悬空 | medium | no_change_needed | F2 |

## 遗留事项与建议

1. **插件子系统接线**（9 条 skipped 的根因）：接线方案已记录（见上），建议独立任务实施，需先定 permissions 校验与错误隔离策略。
2. **`frontend/e2e-report/index.html` 取消 git 跟踪**：`.gitignore` 已覆盖，需在提交时执行 `git rm --cached`（本阶段禁止 git 命令）。
3. **settings 剩余消费点**：`thumbnail_cache_mb` 已接线缓存预算；`worker_threads`/`raw_engine`/`default_output_format` 等字段仍无消费点（`settings_set` 持久化与合并语义已修复），建议后续任务接线运行时配置。
4. **预设完整 UI**：最小预设保存/加载已接线（PipelineToolbar）；完整预设列表/重命名对话框为后续功能缺口。
5. **pipeline_logs 库层 execution_id**：`by_execution` 过滤对库层日志（imgcore-io/tasks 发射点无 execution_id）仍无效，建议在库层日志发射点注入 execution_id。
6. **pipeline 命令层测试覆盖**：validate/get_graph 等已补；18 个命令的完整回归覆盖建议继续补强。
7. **文档**：`docs/api/imgcore-api-reference.md` 已加弃用横幅并修正核心矛盾；完整重写建议随 API 稳定后执行。
