# PhotoPipeline 全面深度审计报告

**版本**:1.0(全细节版)| **审计基准**:`main@6dea95f3`(2026-08-02,cycle-5 backend real-ification 全量工作)| **审计日期**:2026-08-02

## 文档控制

| 项 | 内容 |
|---|---|
| 审计范围 | PhotoPipeline 全仓(前端 ~12,900 行 + 后端 16 crate ~16,400 行 + E2E ~4,100 行 + CI/脚本/文档) |
| 审计方法 | 35 维度并行扫描 → 证据链核验 → 逐条独立验证(默认怀疑)→ 根因模式归纳 → 文档对照三线交叉 |
| 审计规模 | 286 个审查 agent、5849 次工具调用、35 个维度 + 2 轮补充审计 |
| 结果 | 320 候选 → 250 去重 → **246 条验证通过**(220 CONFIRMED / 26 PLAUSIBLE),4 条驳回(假阳性率 1.6%) |
| 严重度分布 | 高 50 / 中 137 / 低 59 |
| 与首轮对比 | 193 条新增,53 条实例级重叠 |
| 交付物 | 本报告 + `docs/audit-2026-08-02-findings.json`(完整证据链,修复阶段按 file:line 定位) |

---

## 一、执行摘要

### 1.1 审计结论

PhotoPipeline 的核心骨架是**真实搭建的**:真实执行链(非 mock)、算子注册表单一来源、双日志体系、基于真实 zip 包的 E2E、批次生命周期契约,均有代码与测试证据(见 §7 亮点)。但开发过程遗留了体系性的**"半接线"缺陷**——功能以"看起来存在"的状态合并进主干,表现为五个特征:

1. **死代码与未接线**:成体系的实现(插件子系统、四级覆盖、V2 状态、hooks)零调用点,功能不可达;
2. **Stub 与参数假实现**:命令/算子以恒值、全 None、NotImplemented、"接收参数但不使用"的方式实现;
3. **门禁体系性失效**:测试恒真断言、CI 从未真实运行、监控装饰化、契约检查器零调用——"绿"不代表正确;
4. **文档-实现系统性脱节**:设计规格与用户指南的承诺约 60% 在代码中无对应物,个别行为与文档**相反**(取消批处理删除已完成输出);
5. **并发与持久化的正确性缺口**:取消是假取消、保存无串行化、重启丢数据——最重的 10 条中 8 条属于此类。

**246 条验证通过的发现归纳为 9 个根因模式,5 个被评为 CRITICAL 级风险(见 §5)。**

### 1.2 数字概览

| 指标 | 数值 |
|---|---|
| 验证通过发现 | **246**(高 50 / 中 137 / 低 59) |
| 验证驳回(假阳性) | 4 |
| 本轮新增 vs 首轮 15 条 | **193 新增**,53 条实例级重叠 |
| 根因模式 | 9(CRITICAL 5 / HIGH 2 / MEDIUM 2) |
| 最大单一模式 | 测试假绿与门禁失效(49 条) |
| 死代码与功能未接线 | 37 条 |
| 契约漂移与 IPC 断裂 | 29 条 |
| 并发竞态与取消失效 | 31 条 |
| 文档-实现脱节(补充审计) | 28 条失实承诺(指南 18 + 达成性 10) |

> 注:246 为**实例级**(file:line)计数,同一根因在不同调用链上的实例分别编号,便于修复追踪;合并根因后独立问题数约为实例数的 60%。

### 1.3 最严重的 10 个问题(数据丢失 / 核心不可用级)

1. **持久化只写不读** — `AppStateHandle::load()`(`crates/imgcore-tui/src/state.rs:96`)全仓库零调用,`main.rs:23` 启动流程从不加载;重启后图库/预设/设置/批历史全部丢失,30s 自动保存随后用空态覆盖磁盘(**数据永久丢失**)。
2. **保存管线必然失败** — `saveGraph/savePipelineAs`(`frontend/src/stores/usePipelineStore.ts:262`)缺 PersistedGraph 必填的 `format_version` 且发送 React Flow 原始边;undo/redo 已修同型问题,主保存路径漏修。
3. **批处理取消删除已完成输出** — `crates/imgcore-tasks/src/batch.rs:228-238` 取消时 `cleanup_written()` 删除本批全部已写文件,与文档承诺"已完成的输出文件保留"**直接相反**;且并发批次共享 `written` 列表(`batch.rs:145`),cancel 会误删**另一批次**的输出。
4. **批处理输出覆盖原图** — `batch.rs:126` 无 src≠dst 防护,输出目录=源目录时**原始照片被覆盖**。
5. **自动保存吞错且不重试** — `state.rs:108` 保存失败静默、无条件清 dirty;`crates/imgcore-state/src/persist.rs:18` save() 无并发串行化,同一 tmp 文件可被写坏 → 过期快照覆盖新状态。
6. **批处理参数全部是死参数** — `batch.rs:165/169` concurrency/retry_count/retry_delay_sec/on_error 四参数只存不用,par_iter 无并发上限;PauseToken 批结束后不复位(`batch.rs:229`),下一批次永久卡死。
7. **FileOutput 恒 NotImplemented** — `crates/imgcore-ops-builtin/src/ops/output.rs:73`,含输出节点的管线整图执行失败(PluginBrowser 公开宣传该算子)。
8. **插件子系统整体死代码** — `crates/imgcore-plugin/src/loader.rs:35`:imgcore-plugin 非 imgcore-tui 依赖,加载器从未被运行时调用;manifest 文档(plugin.toml)与实现(manifest.json)不一致。
9. **预览取消是假取消** — `crates/imgcore-tui/src/commands/preview.rs:153` 只删状态表不停任务;完成回调不校验 execution_id,僵尸渲染覆盖新状态并推送过期 `preview_updated`。
10. **CI 全链路假绿** — ci-e2e.yml 跑 playwright(0 个 vitest 测试);release.yml/sanitizers.yml 缺依赖必败;release.sh 用根包不存在的 feature;check-ipc-contract.sh 零调用;watchdog 四类监控为 no-op。

### 1.4 正面结论(审计确认的真实达成)

1. **后端零 mock 真实执行链**:pipeline_execute/preview_request 共享真实解码→图恢复→evaluate→PNG 渲染链(`pipeline.rs:30-85`),四个关键文件 grep mock/stub 零命中。
2. **算子生态三套断裂体系统一**:OpRegistry 单一来源 + 一致性测试(`operators_consistency.rs` len==10)。
3. **数学级正确性断言**:exposure +1EV → ×2 逐像素 `|p-1.0|<1e-4`(`execution_test.rs:55-67`)。
4. **双日志体系全链路贯通**:LogBuffer(512 环)+ LogBridgeLayer + useLogStore,库层指纹码(§16)真实发射。
5. **E2E 基于真实 zip 包**:global-setup 自动 package.sh + 双隔离 + tauri-driver 自动化。
6. **监控 M1-M9 全装配且自证**:`12-watchdog-self.spec.ts` 注入式自测证明检测器真实工作。
7. **批次生命周期契约完整**:真实进度、取消清理 + `cancel.reset()`(修复一次性 token 毒化)、三错误码重试。
8. **API v2 契约面几乎全建**:58 命令注册、ApiResult 统一错误、app_event 单通道 6+1 事件。

---

## 二、审计范围与方法

### 2.1 范围

| 层次 | 覆盖内容 | 规模 |
|---|---|---|
| 前端 | frontend/src 全部业务代码(9 stores、100+ 组件、12 API 模块、hooks、types、utils) | ~12,900 行 |
| E2E | 17 个 spec + 全套基础设施(watchdog/monitors/webdriver/actions/sequences/global-setup) | ~4,100 行 |
| 后端 | imgcore-tui 全部命令 + 15 个库 crate + 算子库 + 插件 SDK | ~16,400 行 |
| 构建/CI | 9 个 workflow + 7 个脚本 + Makefile.toml + 全部依赖清单 | ~1,000 行 |
| 文档 | 30+ 设计文档 + spec 系列 + 15 篇用户指南 + 验收清单 | ~10,000 行 |

### 2.2 维度清单(35)

**前端(8)**:
- F01 React hooks/effects 正确性(hooks/*、App、routes、main)
- F02 Zustand stores 审计(9 个 store 文件)
- F03 组件渲染逻辑 A(views/panel/pipeline/filmstrip/gallery/layout/common,35 文件)
- F04 组件渲染逻辑 B(batch/widgets/info/shared/settings/plugin-browser/preview/log,30 文件)
- F05 异步与错误吞噬(12 API 模块 + hooks 全部 invoke 调用点)
- F06 类型契约(types/* 10 文件 vs 后端 DTO)
- F07 UX 与设计文档规格差距(App/useKeyboard/routes/关键组件 vs 10 份设计文档)
- F08 utils/事件桥接基础设施(utils、client、events、main)

**契约层(3)**:
- F09 invoke 命令全量比对(grep 前端全部 invoke vs 后端全部 #[tauri::command],名称+参数+返回)
- F10 事件通道全量比对(前后端 emit/listen 名称+payload)
- F11 DTO 序列化往返(serde rename_all/Option/default vs 前端 JSON 形状)

**后端(10)**:
- F12 commands/pipeline.rs 逐行(735 行)
- F13 commands/batch.rs 逐行(556 行)
- F14 files.rs + groups.rs 逐行(575 行)
- F15 preview/operators/presets/settings/system/events/runtime
- F16 state/main/log_buffer/logging/lib/error(持久化往返、事件转发、日志架构)
- F17 并发/竞态/取消语义(全局:CancelToken/PauseToken、锁、spawn、execution_id)
- F18 错误处理(全局:unwrap/expect/panic/错误吞掉)
- F19 ops-builtin 算子逐个语义(2066 行)
- F20 dag + schema(1770 行)
- F21 io/meta/thumb/buffer/color/gps(4400 行)

**插件/安全/性能(3)**:
- F22 plugin/ops-sdk/tasks(2294 行)
- F23 安全(路径遍历/注入/暴露面/FFI 边界)
- F24 性能与资源(大图拷贝/blocking 阻塞/事件风暴/内存增长)

**测试(4)**:
- F25 E2E 17 spec 逐个断言强度
- F26 E2E 基础设施(global-setup/teardown、watchdog 全家、monitors、webdriver、actions、helpers)
- F27 Rust 单元测试质量(各 crate #[test])
- F28 前端单测 + fuzz(12 靶)+ benches(3)

**CI/构建(2)**:
- F29 9 workflow + 7 脚本 + Makefile.toml 逐行
- F30 依赖与构建配置(全部 Cargo.toml/package.json/tsconfig/vite/vitest/playwright/tauri.conf)

**文档对照(2)**:
- F31 前端设计文档逐条规格对照(19 份 docs/frontend/*.md)
- F32 API/后端文档 + 验收清单对照(docs/api、docs/backend、acceptance-checklist、sp3/sp4)

**横切(1)**:
- F33 全库偷懒标记扫描(TODO/stub/placeholder/死代码/旧 REST 遗留)

**补充(2)**:
- 补充 A:spec 设计目标达成性(sp1-sp5/api-v2/cycle-5 计划逐条,见 §7)
- 补充 B:用户指南 15 篇承诺核对(见 §8)

### 2.3 验证协议

1. **扫描**:每维度独立 finder,只报有行号+代码原文证据的候选,最多 10 条,宁缺毋滥;
2. **去重**:按 file:line 精确去重(320 → 250);
3. **验证**:每条候选由独立验证 agent 复核(读取锚定行上下文 ±60 行、检查上层兜底/参数校验/错误路径),**默认怀疑**,证据不足即 REFUTED;本轮 4 条驳回证明验证有效(非橡皮图章);
4. **归纳**:综合 agent 对全部通过项做根因模式归纳、风险矩阵、修复路线图;246 条被 9 个模式全覆盖(29+37+39+31+5+49+12+36+8=246);
5. **交叉确认**:关键结论与首轮审查、两轮补充审计互相印证(如持久化只写不读在 F14/F16/F33 三维度独立命中;取消删文件在 F13/F17 与指南审计双重命中)。

---

## 三、覆盖矩阵(35 维度 × 发现数)

| 维度 | 确认 | 高 | 维度 | 确认 | 高 |
|---|---|---|---|---|---|
| F01 React hooks | 8 | 0 | F18 错误处理 | 3 | 0 |
| F02 stores | 10 | 2 | F19 ops-builtin 算子 | 10 | 1 |
| F03 组件 A | 9 | 2 | F20 dag/schema | 8 | 1 |
| F04 组件 B | 7 | 1 | F21 io/meta/thumb/color | 9 | 1 |
| F05 异步吞噬 | 6 | 1 | F22 插件/SDK/tasks | 8 | 1 |
| F06 类型契约 | 6 | 1 | F23 安全 | 5 | 0 |
| F07 UX/文档 | 7 | 0 | F24 性能 | 7 | 1 |
| F08 utils/桥接 | 6 | 0 | F25 E2E specs | 9 | 3 |
| F09 invoke 比对 | 8 | 2 | F26 E2E 基础设施 | 10 | 4 |
| F10 事件比对 | 6 | 1 | F27 Rust 单测质量 | 7 | 0 |
| F11 DTO 序列化 | 7 | 0 | F28 前端单测/fuzz/bench | 10 | 0 |
| F12 pipeline.rs | 10 | 4 | F29 CI/脚本 | 8 | 5 |
| F13 batch.rs | 7 | 3 | F30 依赖/配置 | 8 | 1 |
| F14 files/groups | 9 | 2 | F31 前端文档对照 | 7 | 0 |
| F15 preview/其余命令 | 6 | 2 | F32 API/验收文档 | 7 | 1 |
| F16 state/main/log | 6 | 3 | F33 偷懒标记扫描 | 5 | 0 |
| F17 并发/取消 | 7 | 3 | 补充A 达成性 | 10 项未达成 | — |
| — | — | — | 补充B 指南承诺 | 18 条失实 | — |

---

## 四、系统性根因模式(9)

### 契约漂移与 IPC 断裂 — 29 条

**定义**:前后端 IPC/类型契约被单边修改:TS 声明、Rust 返回类型、命令参数命名互不匹配,数据在边界处被静默截断/丢弃/错位(缩略图形状、snake_case/camelCase、format_version、事件字段 ts vs timestamp、对话框返回值误用等)。

**根因**:无自动契约校验门禁(check-ipc-contract.sh 零调用);前后端类型各自手写、无编译期对照;V1→V2 平行改版期间 IPC 单边演进,契约从未冻结。

**代表发现**:frontend/src/api/files.ts:22 — files_thumbnails 响应形状与后端不符；crates/imgcore-tui/src/commands/files.rs:127 — files_thumbnails 返回 Vec<SharedImage> vs 前端 {file_id,image_url}[]；frontend/src/api/batch.ts:6 — batch_start params snake_case vs camelCase 静默丢参；frontend/src/stores/usePipelineStore.ts:262 — saveGraph 缺 format_version 保存必失败

### 死代码与功能未接线 — 37 条

**定义**:store/hooks/命令/UI 按钮成体系实现但无调用点或消费方:设置持久化、管线恢复、Override 四级覆盖、Batch V2、插件子系统、快捷键全部悬空,功能「看起来存在」实际不可达。

**根因**:平行改版(V1→V2)后新子系统未完成接线即合并;验收只看编译通过,不做调用图/消费者检查;UI 先行的开发节奏使入口长期悬空。

**代表发现**:frontend/src/stores/usePipelineStore.ts:243 — loadGraph/loadPipeline 全应用零调用；frontend/src/stores/useOverrideStore.ts:101 — 四级覆盖系统为死代码；crates/imgcore-plugin/src/loader.rs:35 — 插件子系统完全未接线；frontend/src/routes/DevelopView.tsx:45 — 分割条拖拽无效(onResize 为空函数)

### Stub 遗留与参数假实现 — 39 条

**定义**:命令/算子/组件以硬编码恒值、占位、恒 None/0 或「接收参数但不使用」方式实现:metadata/histogram/system_info/batch_progress 全恒值,tint/vibrance/angle/多个 batch 参数被忽略,NotImplemented 与 'will be wired later' 长期滞留。

**根因**:以「先通 IPC 后补实现」为开发节奏,补实现任务无限期推迟;命令层用恒值/占位通过类型检查;缺「接收参数必须使用」的静态检查与 stub 登记清单。

**代表发现**:crates/imgcore-tui/src/commands/files.rs:223 — files_metadata 恒返回全 None；crates/imgcore-tui/src/main.rs:62 — batch_progress 载荷硬编码 stub；crates/imgcore-ops-builtin/src/ops/output.rs:73 — FileOutput::process 恒 NotImplemented；frontend/src/App.tsx:127 — Ctrl+B 折叠是 stub('will be wired later')

### 并发竞态与取消失效 — 31 条

**定义**:异步渲染/批处理/保存路径无 execution_id 校验、无互斥与串行化;取消是假取消(任务继续产出结果);过期快照/旧任务覆盖新状态;共享 written/CancelToken 被并发批次互相破坏。

**根因**:状态机契约(execution_id/batch_id/取消语义)只声明不执行;单线程假设被 async 多任务打破;取消与竞态从未纳入验收标准;保存路径无串行化设计。

**代表发现**:crates/imgcore-tui/src/commands/preview.rs:104 — 完成时无 execution_id 校验,旧任务覆盖新任务；crates/imgcore-tasks/src/batch.rs:145 — 并发批次共享 written 列表,cancel 误删他批输出；crates/imgcore-tui/src/state.rs:90 — save() 无串行化,过期快照覆盖新状态；frontend/src/App.tsx:89 — StrictMode 下 app_event 双重订阅

### 错误吞噬与静默失败 — 5 条

**定义**:Rust 端 `let _ =`/前端 fire-and-forget 无 catch 把失败以「成功」形态继续:自动保存吞错、set_params 非对象仍 Ok、执行期错误统一误标、评分错误被吞、单坏图拖垮整批。

**根因**:Rust 端吞 Err 成习惯;前端无 catch 文化;错误路径零测试覆盖;「不报错即成功」的验收标准。

**代表发现**:crates/imgcore-tui/src/commands/pipeline.rs:415 — set_params 非对象静默 no-op 仍返回 Ok；frontend/src/components/info/RatingEditor.tsx:47 — 评分错误被吞+色标无反馈；crates/imgcore-tui/src/commands/files.rs:159 — 单文件失败即整批失败

### 测试假绿与门禁失效 — 49 条

**定义**:e2e 断言恒真/被上轮残留满足/顺序依赖,watchdog 四类监控为 no-op 或格式错配,CI workflow 缺依赖或配置自相矛盾(playwright 跑 vitest、无 tauri CLI、缺 libraw),fuzz 桩靶与只跑 9/12 靶,单测自证自答。

**根因**:测试面向「绿」而非行为;共享应用状态不隔离;CI 从未真实运行过,门禁脚本零调用;无「让门禁红一次」的演练。

**代表发现**:.github/workflows/ci-e2e.yml:50 — E2E CI 不可运行(playwright 跑 0 个 vitest 规格)；frontend/e2e/watchdog/Watchdog.ts:108 — 断言助手为 stub,恒 true；fuzz/fuzz_targets/abi_parser.rs:6 — 不调用任何项目代码的纯桩靶；scripts/check-ipc-contract.sh:1 — 契约脚本未被 CI 调用

### 持久化与数据丢失 — 12 条

**定义**:状态保存只写不读(load() 零调用者,重启全丢)、保存无合并(整表替换清零 v2 字段)、删除不清理关联状态(幽灵选中/悬垂引用/文件复活)、批处理 src==dst 覆盖原图、自动保存间隔 30s 超规格。

**根因**:启动路径遗漏 load() 接线;持久化无版本/合并/串行化语义;删除操作不清理关联状态;无重启冒烟验证,「写盘即持久化」的错觉。

**代表发现**:crates/imgcore-tui/src/main.rs:23 — 启动从不调用 AppStateHandle::load()；crates/imgcore-tui/src/state.rs:96 — load() 全仓库无调用者；crates/imgcore-tui/src/commands/settings.rs:16 — settings_set 整表替换清零；crates/imgcore-tui/src/commands/batch.rs:126 — 输出目录=源目录时覆盖原始照片

### 核心实现缺陷与性能 — 36 条

**定义**:算子与核心库存在公式错误(tetrahedral 权重)、SSE 路径 alpha 污染、参数绕过 schema 校验、缓存失效不传播、EXIF 方向丢弃、IccProfile 不解析、深拷贝放大与全量落盘等正确性/性能缺陷。

**根因**:无 golden 图像测试(测试用全零图/恒等参数);SSE 与标量路径无一致性测试;性能无基准门槛;色彩管理领域知识缺口。

**代表发现**:crates/imgcore-color/src/interpolate.rs:81 — tetrahedral 插值权重公式错误；crates/imgcore-ops-builtin/src/ops/contrast.rs:172 — SSE 路径 contrast<0 时 alpha 污染；crates/imgcore-thumb/src/generate.rs:44 — EXIF 方向从未读取,竖拍缩略图恒横向；crates/imgcore-dag/src/scheduler.rs:156 — 跳过清洁节点不失效下游缓存,输出陈旧

### 输入校验缺失(安全与健壮性) — 8 条

**定义**:命令层与 FFI 边界信任调用方:files_add/groups 不校验存在性、connect 端口名不校验、geocode 不检查 status、dms 度数值域不校验、插件库路径拼接可逃逸且 dlopen 无签名校验。

**根因**:无共享输入校验层;命令层以「调用方可信」假设开发;安全审查缺位;非法输入零测试覆盖。

**代表发现**:crates/imgcore-plugin/src/loader.rs:51 — manifest.name 拼接路径逃逸,dlopen 任意库；crates/imgcore-tui/src/commands/files.rs:74 — files_add 无存在性校验/去重,制造幻影条目；crates/imgcore-gps/src/providers/google.rs:74 — geocode 不检查 status,静默返回 (0,0)；crates/imgcore-tui/src/commands/pipeline.rs:674 — pipeline_validate 缺校验,valid=true 却无法执行

---

## 五、风险矩阵

| 模式 | 影响 | 概率 | 评级 |
|---|---|---|---|
| 契约漂移与 IPC 断裂 | 高 | 高 | **CRITICAL** |
| 死代码与功能未接线 | 高 | 高 | **CRITICAL** |
| Stub 遗留与参数假实现 | 高 | 高 | **CRITICAL** |
| 并发竞态与取消失效 | 高 | 高 | **CRITICAL** |
| 错误吞噬与静默失败 | 中 | 高 | **HIGH** |
| 测试假绿与门禁失效 | 高 | 高 | **CRITICAL** |
| 持久化与数据丢失 | 高 | 高 | **CRITICAL** |
| 核心实现缺陷与性能 | 高 | 中 | **HIGH** |
| 输入校验缺失(安全与健壮性) | 中 | 中 | **MEDIUM** |

---

## 六、修复路线图

**P0 数据丢失与核心不可用** — 验证标准:重启后图库/管线/设置完整恢复;取消后不再收到 preview_updated;并发保存无撕裂;含输出节点管线可执行;每项 P0 修复附回归测试(后端集成测试+前端 smoke)

- 接线 AppStateHandle::load() 到启动流程 — crates/imgcore-tui/src/main.rs:23,29 + crates/imgcore-tui/src/state.rs:96
- save() 串行化 + 错误不吞 + 自动保存 5s — crates/imgcore-tui/src/state.rs:90,108,104 + crates/imgcore-state/src/persist.rs:18,19
- 修复导入双写链路 — frontend/src/components/filmstrip/FilmstripToolbar.tsx:65 + crates/imgcore-tui/src/commands/files.rs:382,370
- 修复 saveGraph/savePipelineAs 的 format_version 与原始边 — frontend/src/stores/usePipelineStore.ts:262,272
- settings_set 合并写入而非整表替换 — crates/imgcore-tui/src/commands/settings.rs:16
- 批处理 src≠dst 防护 — crates/imgcore-tui/src/commands/batch.rs:126
- preview_cancel 真取消 + execution_id 校验 — crates/imgcore-tui/src/commands/preview.rs:104,145,152 + crates/imgcore-tui/src/commands/pipeline.rs:569,580
- 批处理并发互斥与 PauseToken 复位 — crates/imgcore-tasks/src/batch.rs:130,145,251 + crates/imgcore-tui/src/commands/batch.rs:229
- FileOutput::process 实现或禁止输出节点入管线 — crates/imgcore-ops-builtin/src/ops/output.rs:73
- schema 默认值与实现中性值一致 — crates/imgcore-schema/src/builtin_schemas.rs:176

**P1 功能错误** — 验证标准:参数调整端到端生效(UI→IPC→算子→预览像素);竖拍缩略图方向正确;批次统计与实际一致;重启后管线恢复且可执行;每项配行为级断言(像素/事件流断言)

- 修复缩略图/直方图/metadata 契约与实装 — crates/imgcore-tui/src/commands/files.rs:127,223,255 + frontend/src/api/files.ts:22 + frontend/src/stores/useFilmstripStore.ts:147
- tint/vibrance/angle/ColorSpace 参数生效并 clamp — crates/imgcore-ops-builtin/src/ops/white_balance.rs:73,78; contrast.rs:79; crop_rotate_flip.rs:76; color_space.rs:66
- 修复 Contrast/levels SSE alpha 通道污染 — crates/imgcore-ops-builtin/src/ops/contrast.rs:172 + levels.rs:162
- 修复 tetrahedral 插值公式 — crates/imgcore-color/src/interpolate.rs:81
- scheduler 缓存失效沿依赖传播 — crates/imgcore-dag/src/scheduler.rs:156
- batch_status/阶段推导按真实批次语义 — crates/imgcore-tui/src/commands/batch.rs:302,419 + frontend/src/components/batch/BatchProgress.tsx:111
- 接 loadGraph/loadSettings/loadPipeline 调用链 — frontend/src/App.tsx:103 + frontend/src/stores/useSettingsStore.ts:29 + frontend/src/stores/usePipelineStore.ts:296
- 批次参数 snake_case→camelCase — frontend/src/api/batch.ts:6 + frontend/src/stores/useBatchStore.ts:299
- EXIF 方向接入缩略图链路 — crates/imgcore-thumb/src/generate.rs:44 + crates/imgcore-tui/src/commands/files.rs:154
- 修复预览状态机与交互缺失 — crates/imgcore-tui/src/commands/preview.rs:95 + frontend/src/components/preview/PreviewView.tsx:244

**P2 质量与工具链** — 验证标准:CI 全绿且真实执行;fuzz 12 靶全部调度;故意破坏契约/断言时门禁变红;共享状态下 e2e 可重复绿;插件子系统或删除或完整接线

- 修复 e2e 假绿:watchdog 真实接线、断言隔离、去除残留依赖与顺序依赖 — frontend/e2e/watchdog/*、monitors/*、specs/*
- 修复 CI workflows 真实可运行 — .github/workflows/ci-e2e.yml、release.yml、fuzz.yml、sanitizers.yml、benchmark-nightly.yml、ci-linux.yml
- check-ipc-contract.sh 接入 CI + 契约快照测试 — scripts/check-ipc-contract.sh
- 清理或接线死代码(hooks/stores/Override V2/插件子系统/死 URL) — frontend/src/hooks/useTauriEvent.ts:8; frontend/src/stores/useOverrideStore.ts:101; crates/imgcore-plugin/src/loader.rs:35; frontend/src/components/info/InfoPanel.tsx:89
- 补算子 golden 图像测试与 SSE/标量一致性测试 — crates/imgcore-ops-builtin/tests/ops_real_test.rs:127 + crates/imgcore-color/src/transform.rs:145
- 修 fuzz 桩靶、12 靶全注册、vite 双树、e2e-report 跟踪 — fuzz/fuzz_targets/abi_parser.rs:6; fuzz/fuzz_targets/preset_serde.rs:4; frontend/package.json:56; frontend/e2e/playwright.config.ts:13
- 清理未使用依赖与过时文档 — crates/imgcore-tui/Cargo.toml:35 + docs/api/imgcore-api-reference.md:1375

---

## 七、补充审计 A:设计目标达成性(完整矩阵)

# 补充审计 A:设计目标达成性(完整矩阵)

审计基准:SP5 (2026-07-25) + backend-api-v2 (2026-07-26) + backend-real-packaging v2.0 (2026-07-31) 逐条覆盖;SP1 (2026-07-19) 覆盖关键条目;对照 verification.md / ci-cd.md / scripts.md 声称。

## A-1. backend-real-packaging(cycle-5,最新)达成矩阵

| 章节 | 要求原文(摘录) | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| §5 T0 | 前端算子目录由 OpRegistry 派生,10 个 `image.*` 算子 | ✅ | `crates/imgcore-ops-builtin/src/registry.rs` `register_all` 10 算子 + `tests/operators_consistency.rs:44-59`(len==10、前缀 `image.`);`crates/imgcore-tui/src/commands/operators/operators_data.rs:19-43` `all_operators()` 从 registry 派生 | 三套断裂体系已消除 |
| §5 T0 | 旧 id 兼容映射 4 个别名 | ✅ | `crates/imgcore-tasks/src/execution.rs:15-24` `resolve_op_id`(builtin:exposure/tone_curve/raw_input/colorspace) | 别名不在 registry 注册,恢复时统一解析 |
| §6 T1 | `register_all_builtin` 全量 codec 注册,feature 门控 | ✅ | `crates/imgcore-io/src/registry.rs:125-161`(std/raw/jxl/avif/heif);`crates/imgcore-tui/src/state.rs:62-65` 启动调用 | JXL/AVIF/HEIF 已注册(运行桩,见偏差 10) |
| §6 T1 | codec 回环测试 | ✅ | `crates/imgcore-io/tests/codec_roundtrip.rs`(1920×1080 渐变 round-trip + `registry_has_all_builtin_formats`) | — |
| §7 T2 | `build_graph_from_persisted` 图恢复 | ✅ | `crates/imgcore-tasks/src/execution.rs:61-203`(node_skipped/edge_skipped/MissingEdgeNode/input/output 注入/`graph_build` 日志) | — |
| §7 T2 | pipeline_execute 真实执行(替换 100ms sleep mock) | ✅ | `crates/imgcore-tui/src/commands/pipeline.rs:529-596`(graph_empty / no_active_file / running→done→error / preview_updated recomputing/ok/error);`pipeline.rs:30-85` `render_pipeline_for_file` 解码→执行→PNG 渲染缓存 | 无 sleep mock |
| §7 T2 | preview_request 共享真实执行路径 | ✅ | `crates/imgcore-tui/src/commands/preview.rs:25-126` 调 `render_pipeline_for_file` | — |
| §7 T2 | 数学精确断言(exposure +1EV → ×2,f32) | ✅ | `crates/imgcore-tasks/tests/execution_test.rs:55-67`(0.5 → ≈1.0,`\|p-1.0\| < 1e-4`) | — |
| §8 T3 | 后端日志环 + tracing Layer + log_entry 桥 | ✅ | `crates/imgcore-tui/src/log_buffer.rs`(LogBuffer 512 + `LogBridgeLayer:155` + `spawn_log_bridge:259` 200ms);`logging.rs:27-62` 组合 layer | — |
| §8 T3 | 库层指纹码发射 | ✅ | `crates/imgcore-io/src/readers/heif.rs:31/102` decode_start/done;`crates/imgcore-ops-builtin/src/ops/exposure.rs:87` op_process;`execution.rs:210/219` evaluate_start/done | — |
| §8 T3 | useLogStore + `__E2E_LOG_STREAM` + LogView | ✅ | `frontend/src/stores/useLogStore.ts:16-24`(appendStream + CustomEvent);`components/log/LogView.tsx:118-162`(warn/source 筛选 + log-entry DOM);`api/client.ts:9` invoke_ok;`api/events.ts:38-42` log_entry 分支 | — |
| §8 T3 | BatchLog → LogView 迁移 | ✅ | `components/batch/BatchLog.tsx:17-24` 兼容包装渲染 LogView;useBatchStore `type TimelineEntry = LogEntry` | — |
| §9 T4 | BatchScheduler 进度/pause/cancel 清理/失败集 | ✅ | `crates/imgcore-tasks/src/batch.rs:167-272`(逐文件 progress、pause 自旋、`cleanup_written`、`cancel.reset():251`);`pause.rs` | — |
| §9 T4 | BatchTask.apply_preset 真实执行(删 pass-through) | ✅ | `crates/imgcore-tasks/src/task.rs:98-112` 调 build_graph_from_persisted + execute_built_graph | — |
| §9 T4 | batch_status / batch_retry 真实化 | ✅ | `crates/imgcore-tui/src/commands/batch.rs:325-454`(历史 + 实时进度合并 + 阶段推导);`456-547`(batch_not_found/batch_retry_empty/batch_retry_limit/重调度 + `batch_retried`) | — |
| §9 T4 | 前端 preset_id 修正 | ✅ | `frontend/src/stores/useBatchStore.ts:293-299` `presetId \|\| UuidNil`;后端 `batch.rs:71-106` `preset_derived` | — |
| §10 T5 | presets_save 持久化 | ✅ | `crates/imgcore-tui/src/commands/presets.rs:60-79`(dirty+save+`preset_saved`) | — |
| §10 T5 | system_info 真实值 | ⚠️ | `system.rs:41-56`:process_mb(`/proc/self/status` VmRSS)与 thumbnail_cache_count 真实;但 `"preview_cache_mb": state.settings.preview_cache_mb`(**配置值,非 render_cache 目录大小统计**),`total_mb/used_mb` 硬编码 0 | 部分 |
| §10 T5 | system_diagnostics 真实值 | ⚠️ | `system.rs:58-84`:dag_nodes/dag_edges/loaded_plugins/active_tasks/recent_logs 真实;`"cache_hit_ratio": 0.0`(注释"无统计源,如实保持 0") | 部分 |
| §10 T5 | files_open_dialog 真实化 | ✅ | `files.rs:346-383` `app.dialog().file().blocking_pick_files()` + `dialog_opened` 日志;`Cargo.toml:18` tauri-plugin-dialog | — |
| §11 T6 | zip 完整软件包 | ✅ | `scripts/package.sh`(版本单一来源/unzip -t/ELF/可执行/校验和);`Makefile.toml [tasks.package]`;产物 `release/imgcore-0.1.0-linux-x64.zip` 在库 | — |
| §12 T7 | E2E 基础设施(actions/sequences/monitors/fixtures) | ✅ | `frontend/e2e/{actions,sequences,monitors,fixtures/real}` 全部存在;fixtures/real 4 图 + manifest.json | actions 缺 preset.ts/dialog.ts(见未达成 4) |
| §12.7 T7 | 10/11/12 三个新 spec | ✅ | `specs/10-backend-real.spec.ts`(CP1-12×FP1-6 框架)、`11-sequence.spec.ts`(seed 20260731 × 3 轮)、`12-watchdog-self.spec.ts`(M7/M8/M9/degraded it.fails) | — |
| §12.5 T7 | M7-M9 监控 + afterEach 全局 AND | ✅ | `monitors/WatchdogFactory.ts:21-40`(armFullWatchdog M1-M9);`helpers/session.ts:62-86` afterEach 全局断言 | — |
| §12.6 T7 | global-setup:zip 解压启动 + 双隔离 | ✅ | `frontend/e2e/global-setup.ts:74-163`(zip 缺失自动 package.sh、`.e2e-run/` 隔离、XDG_DATA_HOME) | 版本 semver 比对缺失(未达成 5) |
| §12.7 T7 | 13 迁移 + 4 空壳补齐 | ✅ | 17 spec 均含真实断言(如 `06-batch.spec.ts:27-40` batch 真实运行、`08-errors.spec.ts` invoke recovery) | 裸选择器门禁未过(未达成 4) |
| §14 CP2/CP4 | `graph_build`/`params_applied` 指纹链断言 | ⚠️ | 码已发射(`execution.rs:100/195`,commit b2c57caf),但 `10-backend-real.spec.ts:152-160` 断言链**省略这两码**,文件头注释仍称"真实后端不存在"——注释过期 | 见未达成 2 |
| §19 验收 | CP1-12×FP1-6 全命中 | ⚠️ | CP8 cancel/CP9 retry 成功路径/CP11 dialog 未实际触发,文档化偏差(verification.md 偏差 5-7) | 见未达成 3 |
| §13 T8 | 文档更新 | ✅ | `docs/dev/verification.md`、`docs/api/commands.md`(58 命令)、`docs/dev/benchmarks.md`、`docs/testing/e2e-guide.md` 均存在且更新 | verification.md T8 表过期(未达成 6) |

## A-2. backend-api-v2 (2026-07-26)达成矩阵

| 章节 | 要求 | 状态 | 代码证据 |
|---|---|---|---|
| §3 命令集 | 9 域 56 命令 | ✅ | `crates/imgcore-tui/src/main.rs:89-157` 注册 58 个(含 files_select/batch_params 增量) |
| F1-F4,F7 | files.list/add/remove/read/thumbnails | ✅ | `commands/files.rs:33-163` |
| F5 `files.metadata`(新增,含 EXIF 摘要) | ⚠️ | `files.rs:207-239`:返回结构完整但 `image_info: None`、exif 全 `None`、gps `None` — 数据恒空 |
| F6 `files.histogram`(新增) | ⚠️ | `files.rs:250-271`:返回 `vec![0u32;256]` 全零 |
| F8/F9 set_rating/set_tags | ✅ | `files.rs:273-338`(invalid_rating 校验 + 持久化) |
| F10 open_dialog | ✅ | 见 A-1 组 |
| O1-O3 operators.* | ✅ | `commands/operators/mod.rs:21-89` |
| P1-P18 pipeline.* | ✅ | `commands/pipeline.rs` 全部 18 命令真实(参数存储/边/执行/状态/日志) |
| P16 `pipeline.validate` 4 条验证规则 | ⚠️ | `pipeline.rs:614-678`:仅检查空图 + 边引用缺失节点;**无环检测、op_id 有效性、端口连接检查缺失**(环检测只在 connect 时做了) |
| G1-G7 groups.* | ✅ | `commands/groups.rs:9-160`(add_files/remove_files/rename/set_color 均实现) |
| R1-R3 presets.* | ✅ | `commands/presets.rs` |
| B1-B6 batch.* | ✅ | `commands/batch.rs`(含 pause/resume/retry/status) |
| V1-V3 preview.* | ✅ | `commands/preview.rs` |
| S1-S2 settings.* + §6 扩展字段 | ✅ | `imgcore-state/src/settings.rs:38-56`(theme/language/worker_threads/gpu_acceleration/default_jpeg_quality/log_level/max_log_size_mb 全存在) |
| Y1-Y3 ping/info/diagnostics | ⚠️ | `system.rs:17-84`(info 部分真实,见 A-1 组) |
| Y4 system.geocode"修复 stub" | ❌(按 v2)/✅(按 07-31 G18) | `system.rs:95-101` 恒 `not_implemented` — 07-31 规格明确这是**唯一允许**的"已声明不可用"项,G18 达标;按 v2 原承诺未实现 |
| §4 事件单通道 app_event + 6 事件 | ✅ | `crates/imgcore-tui/src/events.rs:27-54`(PreviewUpdated 含 image_url+logs 增量、LogEntry 变体);前端 `types/events.ts` |

## A-3. SP5 (2026-07-25)达成矩阵

| 章节 | 要求 | 状态 | 代码证据 |
|---|---|---|---|
| §2 M1 脚本体系(dev/check/test/clean/release/log.sh + Makefile.toml) | ✅ | `scripts/` 7 文件 + `Makefile.toml` 17 任务(含 package);`check.sh` 9 步 + SKIP_* 环境变量 |
| §3 M2 日志(级别策略/JSON/滚动) | ⚠️ | `logging.rs:27-62`:dev/production 均 `rolling::daily("logs","imgcore.log")` — 与 spec 3.2 表(logs/dev/{date}.json、100MB×3 滚动)不符,文件布局/轮转策略有偏差 |
| §4 M3 CI 矩阵 | ✅ | `.github/workflows/` 9 个文件全存在;ci-linux.yml 含前端 tsc/vitest/vite build;ci-frontend.yml 路径触发 |
| §5 M4 release.sh + release.yml | ✅ | `scripts/release.sh`;`release.yml`(cargo tauri build + upload-artifact + action-gh-release) |
| §6.2 E2E CLI 五条脚本 | ❌ 矛盾 | `frontend/package.json`:实际套件已迁移 vitest(`test:e2e` → vitest),但 `test:e2e:ui/debug/ci/report` 仍指向 playwright;**ci-e2e.yml 跑 `test:e2e:ci` = playwright,实测 0 测试收集** | 见未达成 1 |
| §7 Watchdog M1-M6 六路监控 | ✅ | `frontend/e2e/watchdog/` 8 文件(Console/Process/Timeout/DOM/LogKeyword/Behavior + Watchdog/base) |
| §7.2 M6 降级规则 + §7.5 每测试 ≥1 降级断言 | ⚠️ | `watchdog/BehaviorMonitor.ts` 提供 expectResponsive/expectStateTransition/expectElementResponds;但 17 spec 中非全部测试调用降级辅助(未逐条核验覆盖率) |
| §6.4 22 文件/308 验证点 | ⚠️ | 实际 17 spec/74 用例(07-31 spec 12.7 已修订为 13+3;308 点计数体系被 12.9 废弃) — 按旧 SP5 未达成,按新 spec 达成 |
| §9.2 E2E 版本一致性校验(不匹配→不运行) | ❌ | `global-setup.ts:69-77` 仅用 cargo metadata 版本定位 zip,`E2E_VERSION.compatibleApp` 从未比对,无"不匹配即报错"路径 | 见未达成 5 |
| §10 未解决问题 4:组件测试补充 | ✅ | `frontend/src/__tests__/components/` 10 个组件测试(含 FilmstripPanel、PipelineEditor、LogView.test.tsx) |

## A-4. SP1 (2026-07-19,关键条目)达成矩阵

| 章节 | 要求 | 状态 | 代码证据 |
|---|---|---|---|
| §4/5.1 ImageF32(64B 对齐/ICC/orientation/premultiplied/gain_map) | ✅ | `imgcore-buffer/src/image.rs:36-46`(stride_bytes/color_space/icc/orientation/premultiplied/gain_map)+ `aligned.rs` |
| §5.3 ImageOp trait + 10 内置算子 | ✅ | `imgcore-ops-builtin/src/registry.rs` 10 算子 + schema 全绑定 |
| §5.7-5.11 插件 ABI(extern "C"/dlopen/manifest/lifecycle) | ✅ | `imgcore-plugin/src/{abi,loader,manifest,lifecycle,host_api,permissions,registry}.rs`(`loader.rs:61` dlopen + `SYM_ABI_VERSION`) |
| §5.5/5.6 DAG + 调度 + 缓存 + debounce | ✅ | `imgcore-dag/src/executor.rs:40-70`(dirty 标记 + cached);`scheduler.rs`(debounce) |
| §5.15 撤销/重做 | ✅ | `imgcore-dag/src/undo.rs` |
| §5.18 EventBus | ✅ | `imgcore-dag/src/events.rs` |
| §5.19 文件句柄 LRU | ⚠️ | `imgcore-dag/src/cache.rs`/`imgcore-thumb/src/cache.rs` 有 LRU cache,但未见文件句柄级 LRU(批量每文件 open/close,`task.rs` 无句柄复用) |
| §4 模块布局 imgcore-gpu crate | ❌ | `crates/` 无 imgcore-gpu(15 个 crate 中缺此模块;GPU 接口预留未落地) |
| §8.4 Visual diff(insta) | ❌ | 全仓无 insta/assert_snapshot(仅在 plugin 代码里 grep 到 "instance" 误匹配) |
| §8.9 proptest | ✅ | `imgcore-dag/tests/proptest.rs`、`imgcore-buffer/tests/proptest.rs` |
| §8.10 E2E ≥50 case | ✅ | 74 用例(17 spec) |
| §8.6 跨平台 CI | ✅ | ci-linux.yml(22.04/24.04)+ ci-windows.yml(2022/2025) |
| §9 验收 14(≥6 fuzz 目标) | ✅ | `fuzz/fuzz_targets/` 12 目标 |
| §9 验收 15(ASAN/TSAN/MIRI) | ⚠️ | `sanitizers.yml` 有 ASAN+TSAN;无 MIRI |
| §9 验收 13(cargo audit) | ❌ | 无 audit 步骤(CI 与 scripts 均无) |
| §9 验收 1(coverage ≥80% 门禁) | ❌ | ci-coverage.yml 仅上传 lcov.info,无门禁;无覆盖率数据 |
| §9 验收 8(≥3 示例插件)+ 9(插件手册) | ✅ | `examples/plugins/` 4 个(blur/edge_detect/hue_shift/invert);`docs/plugin-author.md` 存在 |

## A-5. verification.md / ci-cd.md / scripts.md 声称核对

| 声称 | 状态 | 证据 |
|---|---|---|
| "cargo test 400 passed;npm test 125 passed;E2E 17 files/73+1" | ✅(可信) | 测试文件齐全;未重跑全量 cargo test(耗时长) |
| "tsc --noEmit FAIL(2 个 TS2322)" | ❌ 过期 | 实测 `npx tsc --noEmit` **退出码 0**(commit dcb6ccb9 已修) |
| "check.sh FAIL(( num++ ) 缺陷)" | ❌ 过期 | 当前 `check.sh` 用 `PASSED=$((PASSED+1))`(commit 4a986658 已修) |
| "零 mock 残留 grep 期望 0" | ✅ | 对 pipeline/preview/task/batch 四文件 grep 无命中 |
| "裸选择器校验 grep 期望 0" | ❌ | `grep -rn "data-testid" frontend/e2e/specs/`(排除 SEL.) **12 处字面量**(如 `06-batch.spec.ts:33` `[data-testid="batch-start"]`),门禁判据不通过 |
| ci-cd.md "E2E 信息性不 blocking" | 矛盾 | `ci-e2e.yml` 末步 `Check E2E result` 失败即 `exit 1`,是硬门禁 |


---

## 八、补充审计 B:用户指南承诺核对(完整矩阵)

# 补充审计 B:用户指南承诺核对(完整矩阵)

审计范围:`docs/guide/` 全部 15 份文档 vs `frontend/src`(React)与 `crates/`(Rust 后端)。每条判定附真实代码位置。

## B-1. quickstart.md

| 文档章节 | 承诺原文 | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| 导入图片 | 点击 Import 按钮(快捷键 `Ctrl+I`) | ❌ | 仅按钮,无快捷键绑定;`App.tsx:123-155` 全部绑定清单中无 Ctrl+I | Ctrl+I 未绑定 |
| 导入图片 | 支持 RAW / JPEG / PNG / TIFF 等格式 | ⚠️ | `crates/imgcore-io/src/registry.rs:125-154` 注册 jpeg/png/webp/tiff/dng/cr2/nef/arw/raf/jxl/avif(桩)/heif | avif 读取为桩(见失实清单) |
| 导入图片 | 也可以直接将文件拖拽到应用窗口完成导入 | ❌ | 全前端无任何 `onDrop/onDragOver` 文件导入处理(grep 无结果) | 拖拽导入未实现 |
| 调色模式 | 点击图片缩略图自动切换到 Develop 模式 | ✅ | `useAppStore.ts:150-174` selectFile 设置 `mode: 'develop'` | |
| 调节参数 | 拖动中 50ms 刷新,停止后 300ms 刷新 | ⚠️ | `usePipelineStore.ts:441-454` 仅 50ms 防抖 | 无 300ms 尾刷新 |
| 批量导出 | Ctrl+1 返回 Library、Ctrl+Click 多选、Send to Batch 自动切换 | ✅ | `App.tsx:124`;`ImageCard.tsx:142-151`;`useAppStore.ts:196-212` | |

## B-2. interface.md

| 文档章节 | 承诺原文 | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| 布局 | TitleBar 44px / StatusBar 36px / 三栏 | ✅ | `TitleBar.tsx:7`;`StatusBar.tsx:7` | |
| ModeSwitch | Ctrl+1/2/3 切换 | ✅ | `App.tsx:124-126` | |
| ModeSwitch | 切换动画 150ms ease-out | ✅ | `App.tsx:43-49` | |
| 拖拽行为 | TitleBar 为 data-tauri-drag-region | ✅ | `TitleBar.tsx:139` | |
| StatusBar 中段 | RAM 显示;超 80% 变黄、95% 变红 | ❌ | `StatusBar.tsx:112` 仅 `RAM {ramUsage}`;`system.rs:41-56` 中 `total_mb: 0, used_mb: 0` 硬编码 | 无变色逻辑;总量恒为 0 GB |
| StatusBar 右段 | 显示缩放比例 | ❌ | `StatusBar.tsx:111-121` 右段只有硬编码 "sRGB"/"32-bit",无缩放 | |
| StatusBar 右段 | 批处理迷你进度条 | ❌ | `StatusBar.tsx` 无批处理进度 | |
| ImageCard | 60x60px 固定尺寸 | ❌ | `ImageCard.tsx:35-40` 缩略图 52x36,行式卡片 | |
| ImageCard | 悬停右上角评星、OverrideDot | ✅ | `ImageCard.tsx:243-260` | |
| 控件体系 | 共 14 种 Widget 类型(含 Point/Size/Path/Lensfun/Rectangle/Brush/MaskHls) | ❌ | 前端仅 8 个控件组件;`ParamRow.tsx:109-193` 只分发 f32/i32/u32/bool/string/enum/color/curve | Point/Size/Path/Lensfun/Rectangle/Brush/MaskHls 无渲染层 |
| 控件 | 右键菜单:复位默认值、复制/粘贴值 | ❌ | `ParamRow.tsx` 无 onContextMenu;`SliderWidget.tsx` 无 dblclick 复位 | |
| 控件 | 双击复位 | ❌ | 同上 | |
| 面板 | Ctrl+B 切换所有面板展开/折叠 | ❌ | `App.tsx:127` 为空壳(注释 "will be wired later") | |
| 内置算子 | 共 10 个(列出 id 全部) | ✅ | `imgcore-ops-builtin/src/registry.rs:27-136` 10 个算子 id 完全一致 | |
| 全屏 | F11 / Esc 全屏 | ❌ | 无任何全屏实现 | |
| 右键菜单 | 参数行:复位/复制/粘贴 | ❌ | 见上 | |

## B-3. develop.md

| 文档章节 | 承诺原文 | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| 画布 | 滚轮缩放 0.1–4 倍、平移、MiniMap | ✅ | `PipelineEditor.tsx:256-271` minZoom 0.1/maxZoom 4、MiniMap 可拖拽缩放 | MiniMap"可开关"无开关按钮(⚠️) |
| 连线规则 | 无环/端口唯一/类型兼容/禁止自连 | ✅ | `pipeline.rs` connect_nodes 校验;`connectNodes` 后端命令 | |
| 节点操作 | 禁用节点半透明 40%、执行跳过 | ✅ | `DagNode.tsx:33,101` | |
| 复制/重复 | 工具栏按钮(Ctrl+C/Ctrl+D 提示) | ⚠️ | `PipelineToolbar.tsx:98-113` 按钮存在;`usePipelineStore.ts:342-362` | 按钮可用,但 Ctrl+C/Ctrl+D 未绑定;重复偏移 (100,100) ✅ |
| 预览 | 1.25 倍步进 10%–400%、Fit、100%、Before/After | ⚠️ | `PreviewView.tsx:157-165` 1.25 倍/0.1-4 ✓;Before/After 仅左右分屏 | 无 Fill 按钮、"双击 Fit"、原始尺寸按钮 |
| 工具栏 | 撤销(栈上限 50)/重做/删除/复制/重复/保存/校验/缩放/Fit | ✅ | `usePipelineStore.ts:167` 栈上限 50;`PipelineToolbar.tsx:84-134` 全部按钮存在 | |
| 快捷键 | Ctrl+1/2/3、Ctrl+Z、Ctrl+Shift+Z、Ctrl+S、Ctrl+A、Esc、Delete、Ctrl+, | ⚠️ | 见快捷键表 | Ctrl+, 无效果 |
| FAQ | 保存成功后管线不再 dirty | ✅ | `usePipelineStore.ts:274` markClean | |

## B-4. batch.md / batch-processing.md

| 文档章节 | 承诺原文 | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| 队列 | 状态点/进度/重试按钮、5 秒刷新 | ✅ | `BatchView.tsx:64` 5000ms 轮询;`BatchQueueRow.tsx:192-197` 重试 | |
| 控制 | Pause/Resume/Stop | ✅ | `BatchProgress.tsx:126-159`;`useBatchStore.ts:309-351` | |
| 参数 | Concurrency 4(1-16)、Retry 3(0-10)、On Error Pause | ✅(UI) ⚠️(行为) | `BatchControls.tsx:99-146` 字段与默认值一致;但 `schedule_batch`(`commands/batch.rs:58-200`)仅把 params 存入记录,**调度器 `imgcore-tasks/src/batch.rs:145-187` 用 rayon 默认线程池,未按 concurrency 限流、无自动重试、无 on_error 策略** | 设置不产生行为 |
| Preset | 选择预设、导入预设 | ❌ | `BatchControls.tsx:150-160` 下拉只有硬编码 "Default";`presetsApi` 无任何 UI 调用点 | 无法选择/保存/导入预设 |
| Override | None/Template/Group(预留) | ✅ | `BatchControls.tsx:162-174` 与文档一致(文档自认"预留") | |
| 输出格式 | JXL/AVIF/HEIF/PNG/JPEG/TIFF/WebP | ⚠️ | 设置对话框 `SettingsDialog.tsx:338-344` 无 WebP 选项;AVIF/HEIF 编码器为桩 | |
| 日志 | All/Info/Success/Error 过滤、1000 条、自动滚动 | ✅ | `LogView.tsx:121-132` 过滤(含 Warn);`useBatchStore.ts:302` slice(-999) | |
| 日志 | "Retry All Failed" 按钮 | ❌ | `BatchLog.tsx` 仅渲染 LogView,无重试按钮 | |
| 启动验证 | 磁盘空间≥2 倍输出估计 | ❌ | `schedule_batch` 无任何磁盘检查 | |
| 中断恢复 | 状态每 5 秒自动保存 | ❌ | `state.rs:104` 自动保存间隔 **30 秒**;设置项 `autoSaveIntervalMs` 仅前端存在,后端不读取 | |
| 输出命名 | DSC_0123.CR2 → DSC_0123.jpg(仅改扩展名) | ❌ | `commands/batch.rs:97-99` `output_dir.join(原文件名)` — 扩展名不变 | |
| 取消 | 已完成的输出文件保留 | 矛盾 | `imgcore-tasks/src/batch.rs:228-238` 取消时 `cleanup_written()` **删除全部已写文件** | 与文档承诺相反,有数据丢失风险 |
| 预设存储 | `~/.imgcore/presets/` UUID 命名 JSON 文件 | ❌ | 预设存于 `AppState.presets`(`app_state.rs:14`),随状态文件整体持久化 | |
| 状态文件 | `~/.imgcore/state.json` | ❌ | `main.rs:22` `PathBuf::from("imgcore-state.json")`(当前工作目录) | |
| 快捷键 | Ctrl+3、Space 开始/暂停、Escape 取消批处理 | ❌ | Space/Escape 均未绑定(仅 Modal/ContextMenu 的 Esc) | |

## B-5. preview.md

| 文档章节 | 承诺原文 | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| 缩放 | F/Z/Ctrl+0/33%/50%/66% 预设、Fill | ❌ | `PreviewView.tsx` 仅 ZoomIn/Out/Fit 按钮 + 滑块;无键盘绑定、无 Fill 按钮 | |
| 缩放 | 鼠标滚轮缩放(以指针为中心)、Ctrl+滚轮 | ❌ | `PreviewImage.tsx:77-93` 静态 img,无滚轮监听 | |
| 缩放框输入 | 输入精确百分比 | ❌ | 滑块为只读显示,无输入框 | |
| 平移 | 左键/中键拖拽、Shift+滚轮水平、复位 | ❌ | PreviewImage 无任何平移实现 | |
| Before/After | Left-Right / Top-Bottom / Swipe 三种 | ⚠️ | `PreviewView.tsx:245-259` 仅左右分屏 | 缺 Top-Bottom、Swipe |
| 叠加 | 网格(三分/对角线/黄金)、裁剪框、直方图叠加 | ❌ | PreviewView 无任何叠加层 | |
| InfoBar | 分辨率/文件大小/色彩空间/位深/迷你直方图、点击展开 | ❌ | PreviewView 无 InfoBar | |
| 全屏 | F11、全屏工具栏、鼠标到顶部滑入、←/→ 导航 | ❌ | 无全屏实现 | |
| 快捷键速查 | F/Z/Ctrl+0/Space/F11/Esc/←/→ | ❌ | 全部未绑定(见快捷键表) | |

## B-6. pipeline-editing.md

| 文档章节 | 承诺原文 | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| 工具栏 | 自动布局(⟳)、导出 JSON(⬇)、导入 JSON(⬆) | ❌ | `PipelineToolbar.tsx` 无这些按钮;store 无 autoLayout/export/import 函数 | |
| PipelineStatus | 节点数/边数/执行时间 | ❌ | `PipelineToolbar.tsx:136-137` 仅 Computing…/Error 文案 | |
| 添加节点 | 方式二:双击画布空白弹出算子菜单 | ❌ | `PipelineEditor.tsx` 无 onDoubleClick | |
| 选中 | Ctrl+A 全选所有节点 | ❌ | `App.tsx:131-134` Ctrl+A 选中全部**文件**而非节点 | |
| 删除 | Delete 或 Backspace | ⚠️ | `PipelineEditor.tsx:260` deleteKeyCode 仅 "Delete";Backspace 未绑定 | |
| 吸附网格 | 移动时自动吸附 20px | ❌ | `snapToGrid`/`gridSize` 设置仅存在于对话框与类型定义,编辑器未消费 | |
| 撤销 | 深度不限 | 矛盾 | `usePipelineStore.ts:167` 栈上限 50(develop.md 说 50,本文档说无限) | 文档间矛盾,代码=50 |
| 边 | 计算中流动动画 | ✅ | `DagEdge.tsx:13-36` | |
| 双击滑块复位 | 参数值复位 | ❌ | SliderWidget 无 onDoubleClick | |

## B-7. library.md / file-management.md

| 文档章节 | 承诺原文 | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| EXIF | 相机/镜头/焦距/光圈/快门/ISO | ❌ | `files.rs:218-238` `files_metadata` 全部字段**硬编码 None**,`image_info: None` | UI(ExifView)存在但永远无数据 |
| 直方图 | R/G/B 三通道与亮度直方图(后端异步加载) | ❌ | `files.rs:264-270` `files_histogram` 返回**全零** bins | 显示恒为零 |
| 评级/颜色标签 | 悬停星/右键 Set Rating/信息面板 | ✅ | `ImageCard.tsx:158-202`;`RatingEditor.tsx`;后端 `files_set_rating` | |
| 分组 | 创建/重命名/删除/颜色/Add to Group | ✅ | `GroupChips.tsx:87-140`;`useFilmstripStore.ts:177-213` | |
| 自动分组 | 按 EXIF 拍摄日期自动分组,可在设置关闭 | ❌ | 前端无自动分组逻辑;设置无此开关 | |
| 搜索/过滤 | 300ms 防抖、All/Image/RAW | ✅ | `FilterBar.tsx:60-86`;`ImageList.tsx:73-99` | file-management.md 自己写"输入立即生效(无防抖)"与 library.md 300ms 矛盾,代码=300ms |
| 排序 | Name/Date/Size/Type | ⚠️ | `SortBar.tsx:25-30` 存在;但后端 `files.rs:24-27` **size 恒 0、mtime=导入时刻**,按大小/日期排序无意义 | |
| 文件选择器 | Ctrl+O | ❌ | 未绑定 | |
| 拖放导入 | 全屏覆盖层 "Drop images to import" | ❌ | 无任何 drop 处理 | |
| MultiSelectBar | 批处理/评星/添加到分组/移除 | ⚠️ | `MultiSelectBar.tsx:39-64` 仅 Group + Batch 两按钮 | 缺评星、移除 |
| 缩略图 | 4 尺寸 tiny16/small64/medium256/large1024、LRU | ✅ | `types/image.ts:79-80`;`files_thumbnails` 命令 | |
| FileEntry | size=文件大小、mtime=最后修改时间 | ❌ | `files.rs:22-27` size: 0、mtime: 当前时间硬编码 | |

## B-8. settings.md

| 文档章节 | 承诺原文 | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| 设置对话框 | 4 标签页 + 重置/取消/保存 | ✅ | `SettingsDialog.tsx:116-121,481-487` | |
| Smart Debounce | 50-500ms 默认 100,控制预览延迟 | ⚠️ | 对话框字段存在(`SettingsDialog.tsx:272`),但 `usePipelineStore.ts:441` 防抖**硬编码 50ms**,设置不生效 | |
| 缩略图缓存 | 50-1000MB | ✅ | `SettingsDialog.tsx:170-179` | 文案写 "Maximum disk space" 与"内存 LRU"不符(⚠️) |
| GPS Provider | None/Gaode/Baidu/Google | ⚠️ | 字段存在;`system.rs:96-99` `system_geocode` **恒返回 not_implemented** | 即使配密钥也无效 |
| RAW 引擎 | LibRaw / libraw-rs | ⚠️ | 字段存在;实际解码仅 LibRawReader 注册(`registry.rs:139-153`),libraw-rs 未接入 | |
| 工作线程数 | 1-64,控制批处理并行 | ❌ | 对话框无此字段;`Settings` 结构有 `worker_threads: Option<u32>` 但无 UI、无消费 | |
| 内存预算 | 512MB-32768MB | ❌ | 无此字段/UI | |
| 输出格式 | 含 WebP | ❌ | `types/settings.ts:3` OutputFormat 无 webp;对话框无 WebP 选项 | |
| JXL Distance | 0-15,默认 1.0 | ⚠️ | `SettingsDialog.tsx:386-391` 范围 **0.1-5** | |
| 插件目录 | `~/.imgcore/plugins/`,扫描子目录加载 manifest.json | ❌ | 对话框无此字段;`imgcore-plugin` crate 非 imgcore-tui 依赖,**加载器从未被运行时调用**(运行时仅注册内置算子 `state.rs:64-69`) | |
| 快捷键 | "24+ 个全局快捷键" | ❌ | 实际绑定约 10 个(见快捷键表) | |
| 快捷键 | Ctrl+O/Ctrl+I/Ctrl+E/Ctrl+F/Ctrl+D/`/`/`?`/F/Z/Ctrl+0/Space/F11/←/→/Tab/Ctrl+Shift+T/G/I/M/R | ❌ | 均未绑定(见快捷键表) | |

## B-9. override-system.md(全文档)

| 文档章节 | 承诺原文 | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| 层级 | Template/Group/Image/Manual 四级,Manual 最高优先级 | ❌ | `useOverrideStore.ts:5` OverrideLevel = `'all' \| 'template' \| 'group' \| 'image'` — **无 Manual 层**;且 V2 层级未被任何组件消费 | |
| ContextBar | T/G/I/M 四层级按钮 + 覆盖计数 Badge | ❌ | `ContextBar.tsx:62-123` 实际是 PluginBrowser 开关 + "Override" 开关 + 分组过滤芯片 | |
| 表达式 | 表达式覆盖(f(x))、变量、条件、min/max/clamp | ❌ | store 无 expression 字段;`ParamRow.tsx` 的 expression 模式无任何创建入口 | |
| OverrideDot | 三态(灰/黄/蓝 f(x))、悬停 tooltip、单击菜单、继承链 | ❌ | `OverrideDot.tsx:29-41` 静态圆点,无 onClick/tooltip/状态区分 | |
| 覆盖菜单 | Edit Value/Reset to Inherited/Edit Expression/继承链 | ❌ | 无此组件 | |
| 多选覆盖 | "--" 占位、半覆盖态、批量应用 | ❌ | 无实现(多选时 ControlPanel 无特殊处理) | |
| 实际形态 | 仅"Override 开关 + 当前图片的覆盖字典" | ⚠️ | `ControlPanel.tsx:72-91`;`ParameterPanel.tsx:73-91` | 与文档描述的旗舰功能相去甚远 |

## B-10. faq.md / glossary.md / index.md

| 文档章节 | 承诺原文 | 状态 | 代码证据 | 说明 |
|---|---|---|---|---|
| FAQ Q3 | 支持 CR3/NEF/NRW/ARW/SR2/RAF/ORF/PEF/RW2/X3F | ❌ | `format.rs` 检测器仅识别 cr2/dng/nef/arw/raf/jpeg/png/webp/tiff/jxl/avif/heif;`files.rs:354-360` 对话框过滤器无 cr3/nrw/sr2/orf/pef/rw2/x3f | |
| FAQ Q4 | 保存预设(输入预设名称) | ❌ | `savePipelineAs` 无 UI 调用点;工具栏 Save 只是保存当前图 | |
| 术语表 | CSP 配置为 null(不限制) | 矛盾 | `tauri.conf.json` 有明确 CSP 字符串 | |
| 术语表 | 6 个 AppEvents | ⚠️ | `events.rs:14-55` 实际 7 种 | |
| 术语表 | 7 个 Store | ⚠️ | 实际 9 个(含 Toast、Log) | |
| 术语表 | 预设保存在 ~/.imgcore/presets/ | ❌ | 见 batch 行 | |

## B-11. 全部快捷键逐条核对表(穷尽)

| 按键 | 文档声称功能 | 文档出处 | 实现状态 |
|---|---|---|---|
| `Ctrl+1` | 切换到 Library 模式 | quickstart:97、interface:100、develop:155、batch:150、library:152、settings:308 | ✅ 绑定 `App.tsx:124` |
| `Ctrl+2` | 切换到 Develop 模式 | interface:101、develop:155、batch:151、library:153、settings:309 | ✅ 绑定 `App.tsx:125` |
| `Ctrl+3` | 切换到 Batch 模式 | interface:102、develop:155、batch:149、library:154、settings:310、batch-processing:490 | ✅ 绑定 `App.tsx:126` |
| `Ctrl+Z` | 撤销 | develop:156、settings:329、pipeline-editing:330 | ✅ 绑定 `App.tsx:129` → `usePipelineStore.undo` |
| `Ctrl+Shift+Z` | 重做 | develop:157、settings:330、pipeline-editing:331 | ✅ 绑定 `App.tsx:130` |
| `Ctrl+S` | 保存管线 | develop:146、settings:331 | ✅ 绑定 `App.tsx:128` → saveGraph |
| `Ctrl+A` | 全选文件 | develop:159、library:154、settings:322 | ✅ 绑定 `App.tsx:131`(选中文件) |
| `Ctrl+A` | 全选所有**节点** | pipeline-editing:175 | ❌ 未绑定节点全选(绑定的是全选文件) |
| `Esc` | 取消选择/关闭弹窗/退出全屏 | develop:160、library:155、settings:312、preview:392 | ✅ 部分:清空选择 `App.tsx:136`、Modal/ContextMenu 关闭;退出全屏不适用(无全屏) |
| `Delete` | 删除选中节点/文件/边 | develop:161、library:156、settings:333 | ✅ 绑定 `App.tsx:141` + ReactFlow `deleteKeyCode="Delete"`(`PipelineEditor.tsx:260`) |
| `Backspace` | 删除选中节点/边 | pipeline-editing:192、244、settings:333 | ❌ 未绑定 |
| `Ctrl+,` | 打开设置对话框 | develop:162、batch:151、library:157、settings:311 | ❌ 绑定但失效:`App.tsx:152-154` 派发 `imgcore:open-settings` 事件,**全仓库无监听者** |
| `Ctrl+I` | 导入文件 | quickstart:75、faq:71、settings:320 | ❌ 未绑定(仅按钮 `FilmstripToolbar.tsx:84`) |
| `Ctrl+O` | 打开文件选择器 | file-management:47,53、settings:319 | ❌ 未绑定 |
| `Ctrl+E` | 导出(批处理) | settings:321 | ❌ 未绑定 |
| `Ctrl+F` | 聚焦搜索栏 | settings:323 | ❌ 未绑定 |
| `Ctrl+D` | 复制选中节点 | settings:332、pipeline-editing:134 | ❌ 未绑定(仅按钮 `PipelineToolbar.tsx:106-113`,tooltip 谎称 Ctrl+D) |
| `Ctrl+C` | 复制节点到剪贴板 | develop:144(提示) | ❌ 未绑定(仅按钮 `PipelineToolbar.tsx:98-105`) |
| `Tab` | 下一参数控件 | settings:334 | ❌ 未绑定 |
| `Shift+Tab` | 上一参数控件 | settings:335 | ❌ 未绑定 |
| `/` | 聚焦插件搜索 | settings:336 | ❌ 未绑定(`PluginSearch.tsx` 无键盘处理) |
| `?` | 快捷键帮助 | settings:313 | ❌ 未绑定,也无帮助面板 |
| `F` | 适配窗口(Fit) | preview:388、settings:342 | ❌ 未绑定(仅按钮 `PreviewView.tsx:223`) |
| `Z` | 100% 缩放 | preview:389、settings:343 | ❌ 未绑定 |
| `Ctrl+0` | 重置缩放 | preview:389、settings:344 | ❌ 未绑定 |
| `Space` | 切换 Before/After 对比 | preview:390、settings:345 | ❌ 未绑定 |
| `Space` | 开始/暂停批处理 | batch-processing:491、settings:364 | ❌ 未绑定 |
| `F11` | 全屏切换 | preview:391、settings:346、interface:409 | ❌ 未绑定(无全屏功能) |
| `←` | 上一张照片(全屏) | preview:393、settings:347 | ❌ 未绑定 |
| `→` | 下一张照片(全屏) | preview:394、settings:348 | ❌ 未绑定 |
| `Ctrl+Shift+T` | 切到 Template 层级 | settings:354、override-system:477 | ❌ 未绑定(对应 UI 也不存在) |
| `Ctrl+Shift+G` | 切到 Group 层级 | settings:355、override-system:478 | ❌ 未绑定 |
| `Ctrl+Shift+I` | 切到 Image 层级 | settings:356、override-system:479 | ❌ 未绑定 |
| `Ctrl+Shift+M` | 切到 Manual 层级 | settings:357、override-system:480 | ❌ 未绑定(Manual 层级不存在) |
| `Ctrl+Shift+R` | 清除当前参数覆盖 | settings:358、override-system:481 | ❌ 未绑定 |
| `Ctrl+B` | 切换所有面板展开/折叠 | interface:339 | ❌ 空壳 stub(`App.tsx:127`,注释 "will be wired later") |
| `Ctrl+Click` | 多选(切换) | quickstart:98、interface:179、library:93、file-management:170 | ✅ `ImageCard.tsx:142-147` |
| `Shift+Click` | 范围选择 | interface:180、library:94、file-management:171 | ✅ `ImageCard.tsx:145-147` → `selectRange` |

**统计:文档声称快捷键约 35 条(含组合),实际绑定且有效 10 条;绑定但无效 2 条(Ctrl+,,Ctrl+B);未绑定 23 条。**


---

## 九、完整发现清单(246 条,全证据链)

> 格式说明:每条发现含标题、证据链(claim,含代码原文引用)、失败场景(具体输入/状态/时序 → 错误结果)、来源维度。按 9 个根因模式 + 其他分组,组内按严重度排序。`severity`:HIGH=明确功能错误/数据风险,MEDIUM=明显缺陷,LOW=次要;`verdict`:CONFIRMED=独立验证完全成立,PLAUSIBLE=部分成立或影响弱于所述。


## 附录组 P1 契约漂移与 IPC 断裂 — 36 条

### F-001 [HIGH|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:127`
**标题**:files_thumbnails 返回 Vec<SharedImage> 而文档/前端契约是 {file_id,image_url}[]
**证据链(claim)**:后端签名 `files_thumbnails(...) -> ApiResult<Vec<SharedImage>>`（ImageF32 全像素序列化，含 width/height/pixels），而 commands.md 与 frontend/src/api/files.ts 声明 `{ file_id: string; image_url: string }[]`；前端 useFilmstripStore.ts:147 `entries.set(id, { file_id: id, size, image_url: images[i]?.image_url ?? '' })`，注释自称“Phase 1: thumbnails returns JSON {file_id, image_url}[]”。
**失败场景**:打开图库 → loadThumbnails 收到 ImageF32 对象数组，images[i].image_url 恒 undefined → ''，胶片条/画廊缩略图全部空白；且每次调用经 IPC 全量传输像素（medium 尺寸约 1MB/张，100 张即 100MB），性能灾难。
**来源维度**:F32-api-backend-docs-gap

### F-002 [HIGH|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:131`
**标题**:files_thumbnails 返回 Vec<SharedImage> 而前端按 {file_id,image_url} 消费
**证据链(claim)**:后端签名 `pub async fn files_thumbnails(...) -> ApiResult<Vec<SharedImage>>`（files.rs:127-131），SharedImage = Arc<ImageF32>（imgcore-buffer/src/image.rs:465），其 Serialize 实现序列化完整像素（image.rs:268-286 `state.serialize_field("pixels", self.pixels.as_slice())?`）；前端却声明 `api.invoke<{ file_id: string; image_url: string }[]>('files_thumbnails', ...)`（frontend/src/api/files.ts:22-23）并直接当 img src 用（frontend/src/stores/useFilmstripStore.ts:137-147 `images[i]?.image_url ?? ''`，GalleryCard.tsx:70、ImageCard.tsx:222）。
**失败场景**:图库/胶片条加载缩略图：即使参数名修复，返回对象里没有 image_url 字段 → `<img src={undefined}>` 缩略图全空白；同时每张图整幅 f32 像素数组经 IPC JSON 序列化（2000x3000x3 ≈ 7200 万浮点数），数十张图即数 GB 载荷，可致前端卡死或 OOM。
**来源维度**:F09-invoke-contract

### F-003 [HIGH|CONFIRMED] `frontend/src/api/batch.ts:6`
**标题**:batch_start 的 params 键名 snake_case 与后端 camelCase 不符,静默丢参
**证据链(claim)**:前端发送 `{ req: { presetId, fileIds, params } }`,params 为 types/api.ts:33-39 的 snake_case 形状 `{ concurrency, retry_count, retry_delay_sec, on_error, output_dir? }`;后端 BatchParamsInput 声明 `#[serde(rename_all = "camelCase")]`(crates/imgcore-tui/src/commands/batch.rs:17-25),期望 retryCount/retryDelaySec/onError/outputDir。serde 无 deny_unknown_fields 时未知键被静默忽略,仅 concurrency(两拼写相同)生效。BatchControls.tsx:128/140 提供的 retry_count、on_error 控件确实写入 store.params 并被发出。
**失败场景**:用户在批处理面板把 retry_count 设为 1、on_error 设为 'skip' → batch_start 后这些值全部被忽略,后端按默认 retry_count=3/retry_delay_sec=5/on_error='pause' 运行;output_dir 同样被丢弃,输出文件写入进程工作目录 '.'(batch.rs:209),用户配置的输出位置静默失效
**来源维度**:F06-types

### F-004 [HIGH|CONFIRMED] `frontend/src/api/files.ts:22`
**标题**:files_thumbnails 响应形状与后端不符,缩略图永不显示
**证据链(claim)**:前端声明 `api.invoke<{ file_id: string; image_url: string }[]>('files_thumbnails', { fileIds, size })`,而后端 `files_thumbnails -> ApiResult<Vec<SharedImage>>`(SharedImage = Arc<ImageF32>,imgcore-buffer/src/image.rs:268 的 Serialize 输出 width/height/pixels 全像素 f32 数组,无 image_url/file_id 字段)。useFilmstripStore.loadThumbnails 中 `images[i]?.image_url ?? ''` 恒得 '',ImageCard `<img src="">` 空白;每次滚动还通过 IPC 传输整幅像素 JSON(小图每张数百 KB,large 级可达 MB 级)。后端也从不 emit thumbnail_ready(AppEvent::ThumbnailReady 仅枚举声明),30s 重试循环空转。
**失败场景**:启动后端导入图片 → 胶片条每张卡片缩略图位置空白/破图,滚动列表触发 files_thumbnails 传输巨大像素 JSON 卡顿,且 08-errors E2E 所见 toast 只是 decode 失败,成功路径同样无图。
**来源维度**:F05-async-errors

### F-005 [HIGH|CONFIRMED] `frontend/src/api/files.ts:23`
**标题**:files_thumbnails 响应形状不符:后端返回 ImageF32 像素数组
**证据链(claim)**:前端类型化为 `api.invoke<{ file_id: string; image_url: string }[]>`(api/files.ts:23),而后端 files_thumbnails 直接返回 `ApiResult<Vec<SharedImage>>`(crates/imgcore-tui/src/commands/files.rs:131),SharedImage = Arc<ImageF32>,其 Serialize 输出为 width/height/stride/channels/color_space/icc/orientation/premultiplied/image_id/pixels/gain_map 12 个字段(crates/imgcore-buffer/src/image.rs:268-287),pixels 为整幅原始 f32 数组,根本没有 file_id/image_url。useFilmstripStore.loadThumbnails 取 `images[i]?.image_url ?? ''`(行 147)恒得空串。
**失败场景**:图库胶片条加载缩略图 → 每个 file 的 ImageCard 渲染 `<img src="">`(ImageCard.tsx:222)全为空白/破图;且每次滚动传输整幅像素 JSON(64px 缩略图即 ~16KB 浮点/张),图库核心 UI 不可用
**来源维度**:F06-types

### F-006 [HIGH|CONFIRMED] `frontend/src/api/settings.ts:43`
**标题**:设置只写不读:loadSettings 无调用方且 5 个字段假接线
**证据链(claim)**:toFrontend 硬编码 UI-only 字段:`autoSaveIntervalMs: 5000, thumbnailSize: 'medium', showGrid: true, snapToGrid: true, gridSize: 20`(注释自认 'not persisted on backend')。全仓 grep 确认 loadSettings 无任何调用方,后端从不 emit 'settings_changed'(events.ts:60 的 case 是死分支),App.tsx init 也未调用 → store.settings 永远是 DefaultSettings。SettingsDialog.tsx 中 Auto-save interval 滑块(292)、Thumbnail size 下拉(186)、Show grid/Snap to grid/Grid size(207-242)编辑的字段无后端字段、无消费者(前端除 settings 模块外零使用)。
**失败场景**:用户保存设置后重启:后端已存的 gps_api_keys/输出格式/raw_engine 等从未被读回,对话框永远显示默认值;此时用户点一次 Save,handleSave→saveSettings 把 DefaultSettings(空 gpsApiKeys、theme 'dark' 等)整体写回 settings_set,覆盖后端先前保存的全部设置 → 设置数据丢失。
**来源维度**:F04-components-B

### F-007 [HIGH|CONFIRMED] `frontend/src/components/widgets/CurveWidget.tsx:51`
**标题**:CurveWidget 数据形状与 tone_curve 算子 LUT 完全错配
**证据链(claim)**:CurveWidget 以 `CurvePoint[] = {x,y}` 为值契约(`const points = value.length >= 2 ? value : DEFAULT_CURVE;`,DEFAULT_CURVE 为 {x,y} 对象数组),但算子 tone_curve 的参数字段是扁平 LUT:imgcore-ops-builtin/src/ops/tone_curve.rs 中 `self.params["curve_r"].as_array().map(|a| a.iter().filter_map(|v| v.as_f64())...)`,schema 定义为 items type number(maxItems 256)。ParamRow.tsx:181 `value={(value as Array<{x,y}>) ?? []}` 原样直传。双向皆坏:①加载默认值 `[0.0, 1.0]`(数字数组)进 widget 后 `points=[0,1]`,`draw()` 中 `sorted[0].x` 为 undefined → moveTo(NaN) 画布空白;②任何点击编辑产出 `{x,y}` 对象数组,写回节点参数后算子 `as_f64()` 过滤掉全部对象得到空 LUT → 曲线退化为恒等,编辑静默无效。
**失败场景**:Develop 模式拖拽 tone_curve 曲线并保存/运行 → 渲染结果与编辑前完全一致(曲线被丢弃为 identity,无任何错误提示),且节点参数被污染为数字+对象混合数组,再次加载时 widget 渲染 NaN 坐标。
**来源维度**:F04-components-B

### F-008 [HIGH|CONFIRMED] `frontend/src/stores/useFilmstripStore.ts:147`
**标题**:缩略图 IPC 契约断裂:image_url 恒为空串
**证据链(claim)**:后端 files_thumbnails 返回 `ApiResult<Vec<SharedImage>>`(ImageF32 serde 结构体,字段为 width/height/pixels...,无 image_url),前端 filesApi.thumbnails 却声明为 `api.invoke<{ file_id: string; image_url: string }[]>('files_thumbnails', ...)`(frontend/src/api/files.ts:23),store 中 `entries.set(id, { file_id: id, size, image_url: images[i]?.image_url ?? '' })` 使 image_url 恒为 `''`;ImageCard:222 直接 `<img src={thumbnail.image_url}>`。且后端从未 emit thumbnail_ready 事件(events.rs 仅定义,无发射点),App.tsx:74 的监听器永不触发。
**失败场景**:导入任意图片→loadThumbnails 收到 ImageF32 数组→`images[i]?.image_url` 为 undefined→img src=""→胶片条全部缩略图空白/破图;E2E 02 spec 只数 ImageCard 元素不校验图像加载,故测试通过
**来源维度**:F33-lazy-scan

### F-009 [HIGH|CONFIRMED] `frontend/src/stores/usePipelineStore.ts:262`
**标题**:saveGraph/savePipelineAs 缺 format_version 必填字段,保存必失败
**证据链(claim)**:saveGraph 构造的 graph 为 `{ nodes: current.nodes, edges: current.edges, metadata: {...} }`,savePipelineAs 同(行 283-288),均不含 format_version;而后端 PersistedGraph 的 `pub format_version: u32` 无任何 #[serde(default)](crates/imgcore-dag/src/persistence.rs:13),缺失即 serde 反序列化失败。同一文件 undo() 注释(行 184-186)自证:'format_version 为 PersistedGraph 必填字段(后端 serde 无默认值——缺失 → pipeline_set_graph 反序列化失败 invoke_error,E2E 03 实测)'。types/pipeline.ts:66 注释称'saveGraph 兼容缺失(后端 serde 校验)'与后端行为相悖。
**失败场景**:用户在 PipelineToolbar 点击 Save 或按 Ctrl+S(App.tsx:128)→ saveGraph 发送无 format_version 的图 → pipeline_set_graph 报 missing field `format_version` → 每次保存必现 'Failed to save graph' toast,显式保存永远失败
**来源维度**:F06-types

### F-010 [HIGH|CONFIRMED] `frontend/src/stores/usePipelineStore.ts:272`
**标题**:saveGraph/savePipelineAs 发送的图缺 format_version 且边为 React Flow 形状，pipeline_set_graph 必然反序列化失败
**证据链(claim)**:saveGraph 构造 "const graph = { nodes: current.nodes, edges: current.edges, metadata: {...} }; await pipelineApi.setGraph(graph);"（usePipelineStore.ts:262-272），savePipelineAs 同构（:283-288）。但后端 PersistedGraph 的 "pub format_version: u32"（crates/imgcore-dag/src/persistence.rs:13）无任何 serde default，PersistedEdge 的 "pub src: Uuid / pub dst: Uuid"（persistence.rs:43-47）也无 default——而前端发送的是 React Flow 形状边（source/target）。同一文件 undo/redo 路径（:184-198）已补 "format_version: 1" 并映射 "src: e.source_node ?? e.source" 等，注释自证："缺失 → pipeline_set_graph 反序列化失败 invoke_error，E2E 03 实测"。saveGraph 未做同样处理。
**失败场景**:编辑管线后点击工具栏 Save（PipelineToolbar handleSave → saveGraph）：pipeline_set_graph 收到缺 format_version、边缺 src/dst 的 JSON → serde 报 missing field `format_version`（及 `src`）→ invoke 拒绝 → console.error + toast，active_pipeline 不更新；savePipelineAs（pipeline_save）同样 100% 失败。
**来源维度**:F11-dto-serde

### F-011 [MEDIUM|CONFIRMED] `crates/imgcore-io/src/format.rs:41`
**标题**:NEF/ARW 启发式读错字段,普通 TIFF 可被误判为 NEF
**证据链(claim)**:`if data.len() >= 16 && data[8] >= 8 { if data[12] == 0x4E || data[12] == 0x01 { return Some("nef") } if data[12] == 0x10 { return Some("arw") } }`（format.rs:41-49）。注释声称"首条目 tag 低字节匹配"，但 data[12] 是 IFD0 首条目 type 字段的低字节（tag 在 [10..12]），0x01 恰是合法 TIFF 类型 BYTE——与刚修复的 DNG 误判（format.rs:34-39 注释明言"仅凭 IFD0 count >= 8 会把普通 TIFF 误判"）属同一类缺陷但未修，且偏移引用与注释不符。
**失败场景**:构造/遇到 IFD0 条目数≥8 且首条目 type=BYTE(0x0001) 的普通 TIFF → detect 返回 "nef" → 路由到 LibRawReader 而非 StdImageReader，TIFF 解码失败或产生错误的去马赛克结果；同判据的 0x10 也不属于 TIFF 标准 type。
**来源维度**:F21-io-meta-thumb-color

### F-012 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:159`
**标题**:files_thumbnails 单文件失败即整批失败，一格坏图空白全片
**证据链(claim)**:files.rs:153-161 循环内 `get_or_generate(...).map_err(|e| api_err!("generate_error", ...))?` 遇任一文件解码失败即整命令返回 Err；前端 loadThumbnails 捕获后仅 `console.warn('Failed to load thumbnails:', e)`（useFilmstripStore.ts:150-152），该批次所有缩略图（含可正常解码的）均不落库，且条目已存在（image_url 空串）后 missingIds 为空、不再重试（ImageList.tsx:129）。
**失败场景**:可见区内混入一张损坏/不支持格式的图片 → 同批其余 20 张正常图片的缩略图也全部空白；无 per-file 错误隔离，用户无法定位是哪个文件导致。
**来源维度**:F14-files-groups

### F-013 [MEDIUM|PLAUSIBLE] `crates/imgcore-tui/src/commands/pipeline.rs:707`
**标题**:pipeline_status 的 state 为 'running' 不在前端联合类型中，node_states 必填字段从不返回
**证据链(claim)**:后端 PipelineStatusResponse "state: ps.state.clone()"（pipeline.rs:707）取值为 idle|running|done|error（state.rs:24 注释），且响应字段为 node_count/edge_count；前端 PipelineStatus 联合类型是 "state: 'idle' | 'computing' | 'done' | 'error'"（frontend/src/types/pipeline.ts:83）且 "node_states: Record<string, NodeState>" 为必填（:84）。
**失败场景**:执行期间轮询 getStatus()：status.state 实为 'running'，前端比较 === 'computing' 永不成立，执行中状态判断全部落空；读取 status.node_states 得到 undefined。
**来源维度**:F11-dto-serde

### F-014 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/pipeline.rs:726`
**标题**:pipeline_logs 按 execution_id 过滤但库日志无该字段:面板近空
**证据链(claim)**:pipeline_logs 用 `wrapper.0.log_buffer.by_execution(execution_id, max)`(第 726 行)过滤;全仓 grep 证实 imgcore-io/imgcore-dag/imgcore-ops/imgcore-tasks 的 tracing 事件(decode_done/encode_done/op_process/evaluate_start/evaluate_done/params_applied/graph_build 等)均无 execution_id 字段,携带该字段的仅 pipeline.rs 第 73/76 行两条 info。
**失败场景**:前端日志面板调用 getLogs(maxCount) 期望看到解码/算子/求值日志;实际每次执行最多返回 write_done、preview_rendered 两条,算子执行证据(错误与耗时)全部被过滤掉,spec §16 要求的按执行追溯日志在 UI 上不可用。
**来源维度**:F12-pipeline-rs

### F-015 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/settings.rs:13`
**标题**:Settings 全部字段装饰性：后端无任何消费点，改设置零效果
**证据链(claim)**:全仓 grep 显示 Settings 的字段在 imgcore-tui 中除 system.rs 的读取上报外无任何消费点：worker_threads 恒硬编码 runtime.rs:10 `worker_threads(2)`，thumbnail_cache_mb 与 state.rs:60 的 `ThumbnailCache::new(100)` 无关，smart_debounce_ms/raw_engine/default_output_format/default_output_dir 在 batch.rs 与 execution 中均无读取。settings_set 验证并持久化了一组永不生效的配置。
**失败场景**:用户在设置面板把 thumbnail_cache_mb 从 100 改成 1000 或切换 raw_engine/default_output_format → settings_set 返回 Ok，但缩略图缓存容量仍为 100、批处理输出格式不受影响，行为零变化，设置 UI 形成"已保存但无效"的假象。
**来源维度**:F15-preview-ops-rest

### F-016 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/settings.rs:16`
**标题**:settings_set 整表替换无合并：前端每次保存把 v2 设置字段清零
**证据链(claim)**:settings_set 直接 `state.settings = value`（settings.rs:16）整表替换；配套前端 frontend/src/api/settings.ts:69-76 的 toBackend 恒把 preview_cache_mb/auto_clear_cache/worker_threads/gpu_acceleration/default_jpeg_quality/plugin_directory/log_level/max_log_size_mb 序列化为 null，而 toFrontend（settings.ts:43-50）从不回读这些字段——后端 Option 字段有 #[serde(default)]，null 会被接受为 None 并持久化。
**失败场景**:用户修改任意设置（如 thumbnail_cache_mb）后保存 → toBackend 携带 null 发送全部 v2 字段 → settings_set 整表替换 → 原先持久化的 log_level/worker_threads/gpu_acceleration/plugin_directory 等被永久写成 null；后续 settings_get 返回 None，配置静默丢失且无任何合并/保留逻辑。
**来源维度**:F15-preview-ops-rest

### F-017 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/main.rs:62`
**标题**:batch_progress 事件载荷硬编码 stub：state/stages/elapsed 全为常量
**证据链(claim)**:main.rs:59-74 的 emit 用 serde_json::json! 硬编码 {"kind":"batch_progress","state":"running","stages":[],"elapsed_sec":0,"eta_sec":null},完全忽略后端 events.rs:15-26 AppEvent::BatchProgress 类型中真实可用的 state/stages/elapsed_sec/eta_sec 字段(该类型变体从未被使用);前端 useBatchStore.ts:407-409 每次事件把 s.status.elapsed_sec 覆写为 0、stages 覆写为 [],432-433 的 'completed'/'cancelled' 分支因 state 恒为 running 永不触发,391-394 使暂停后到达的进度事件把 isPaused 回滚为 false。
**失败场景**:批处理运行 30 秒:每处理一个文件发出的进度事件都把 elapsed_sec 重置为 0、stages 清空,UI 计时恒 0、无阶段列表;用户点击暂停后若队列中仍有进度事件到达,isRunning 被置回 true、isPaused=false,暂停状态被回滚;批次完成/取消时事件流永不携带 completed/cancelled,item 状态仅靠 BatchView 5s 轮询兜底。
**来源维度**:F08-utils-infra

### F-018 [MEDIUM|CONFIRMED] `crates/imgcore-tui/tests/pipeline_execute_test.rs:9`
**标题**:pipeline 命令层 18 个命令全部无测试，仅测 RwLock 字段读写
**证据链(claim)**:pipeline_execute_test.rs 的两个测试只对手工构造的 `PipelineRunState` 做 `s.write().unwrap(); s.state = "running".into()` 字段赋值后读回断言——不接触任何 pipeline_* 命令。grep imgcore-tui/tests 无任何 pipeline_add_node/connect_nodes/set_params/execute/validate/status 引用；state_test.rs 的 save+load 无内容断言，e2e_commands.rs 的 test_app_state_handle_serde 甚至 `let _ = handle;` 后直接结束。
**失败场景**:pipeline_connect_nodes 的环检测接线错误、pipeline_duplicate_node 复制错参数、pipeline_execute 的 running→done/error 状态机与 preview_updated 日志增量出错，测试套件全部绿灯——状态机转换与 18 个命令无任何回归保护。
**来源维度**:F27-rust-tests

### F-019 [MEDIUM|CONFIRMED] `frontend/e2e/specs/00-smoke.spec.ts:30`
**标题**:00-smoke invoke_ok 由启动历史满足,不验当前响应
**证据链(claim)**:「backend responds: invoke_ok entries present in log stream」断言 `(s) => s.some((e) => e.code === 'invoke_ok')`（第 30 行）——__E2E_LOG_STREAM 为追加流，应用由 global-setup 提前启动，启动时 pingBackend → system_ping 的 invoke_ok 在测试 attach 前就已入流；断言验证的是历史缓冲而非当前可达性，后端在 attach 后死亡该测试仍通过；第 17-23 行 '__E2E_LOG_STREAM is populated' 同理（任何历史条目即可满足）。
**失败场景**:tauri-driver attach 成功但后端进程在启动后即崩溃/挂起，流中仍保有启动期的 invoke_ok 条目，两条断言全部通过，'backend responds' 冒烟承诺落空。
**来源维度**:F25-e2e-specs

### F-020 [MEDIUM|CONFIRMED] `frontend/src/components/panel/ContextBar.tsx:92`
**标题**:ContextBar 分组过滤按钮与图像列表脱钩（写 V1 字段，列表读 V2 字段）
**证据链(claim)**:ContextBar.tsx:55-56 读取并写入 Filmstrip V1 字段 `filterMode/filterGroupId`（line 92-108 `setFilterMode('all')`/`setFilterMode('group'); setFilterGroupId(g.id)`），而 ImageList.tsx:66-67,76-83 过滤依据是 V2 字段 `activeGroupId/filterText/filterType`（`if (activeGroupId) { ... groupFileIds.has(f.id) }`），V1 字段在 store 外仅 ContextBar 一处消费者。
**失败场景**:Develop 模式选中节点后在右侧面板点击某个分组名或 All 按钮 → 仅按钮高亮变化，左侧图像列表不做任何过滤，用户误以为分组已生效
**来源维度**:F31-frontend-docs-gap

### F-021 [MEDIUM|CONFIRMED] `frontend/src/components/panel/ContextBar.tsx:117`
**标题**:Collapse panel 按钮无 onClick 事件处理器,完全无响应
**证据链(claim)**:第117-120行渲染 `<ToolbarButton icon={<PanelLeftContract24Regular />} title="Collapse panel" />` 但未传 onClick;同时 ResizablePanel 的 `collapsed`/`onToggleCollapse` 在 DevelopView/LibraryView 中均未接线,折叠功能全链路未实现
**失败场景**:用户在任意视图点击 'Collapse panel' 按钮 → 无任何事件、无任何 UI 变化,按钮为不可操作的装饰件
**来源维度**:F03-components-A

### F-022 [MEDIUM|PLAUSIBLE] `frontend/src/components/settings/SettingsDialog.tsx:123`
**标题**:设置对话框规格 19 个字段缺失 10 个
**证据链(claim)**:对照 settings-dialog-design §4.1-4.4 字段表：General 缺「Debounce (ms)」「Preview Cache」「Auto Clear」（实现仅 Theme/Language/Cache size/Thumbnail size/网格三项，line 123-243）；Backend 缺「Worker Threads」「Memory Budget」「GPU Acceleration」（line 246-321）；Output 缺「JPEG Quality」（line 323-432）；Advanced 缺「Plugin Directory」「Log Level」「Max Log Size」（line 434-479）。
**失败场景**:用户无法在设置中配置规格规定的防抖延迟、预览缓存上限、退出清缓存、线程数、内存预算、GPU 加速、JPEG 质量、插件目录、日志等级/大小等项
**来源维度**:F31-frontend-docs-gap

### F-023 [MEDIUM|CONFIRMED] `frontend/src/stores/useBatchStore.ts:299`
**标题**:batch 参数 snake_case 与后端 camelCase 不匹配，用户配置被静默丢弃
**证据链(claim)**:后端 "#[serde(rename_all = \"camelCase\")] pub struct BatchParamsInput { concurrency, retry_count, retry_delay_sec, on_error, output_dir }"（crates/imgcore-tui/src/commands/batch.rs:17-25）期望键 retryCount/retryDelaySec/onError/outputDir；前端 "await batchApi.start(presetId || UuidNil, fileIds, get().params)"（useBatchStore.ts:299）发送的 BatchParams 是 snake_case："retry_count: number; retry_delay_sec: number; on_error: ..."（frontend/src/types/api.ts:33-39）。serde 未知字段默认忽略、Option 缺失→None，params_from_input（batch.rs:35-52）回落 BatchProcessParams::default()（retry_count=3, retry_delay_sec=5, on_error="pause"）。
**失败场景**:BatchControls 把 on_error 改为 'skip'（:140 updateParams({ on_error: data.value })）或 retry_count 改为 0 → 请求中只有 concurrency 生效，onError/retryCount 为 None → 批处理仍按默认重试 3 次、出错即暂停而非跳过——用户配置静默失效。
**来源维度**:F11-dto-serde

### F-024 [MEDIUM|CONFIRMED] `frontend/src/stores/usePipelineStore.ts:470`
**标题**:pipeline_execute 声明返回 string 实为对象，且 execute() 在后端异步执行完成前即置 done
**证据链(claim)**:后端返回 "Ok(serde_json::json!({ \"execution_id\": execution_id }))"（crates/imgcore-tui/src/commands/pipeline.rs:595），实际渲染在 "tokio::spawn"（:569）后台执行；前端却声明 "execute: () => api.invoke<string>('pipeline_execute')"（api/pipeline.ts:37），并在 "await pipelineApi.execute(); set((s) => { s.pipelineState = 'done'; })"（usePipelineStore.ts:469-470）中立即置 done——此时 pipeline_status 仍报 "running"。
**失败场景**:触发 execute：invoke 返回即置 'done'（后端渲染仍在进行，pipeline_status 报 running）→ 状态栏/预览区显示 Done 但图像数秒后才就绪；期间渲染失败只能等后续 'error' 事件纠正，UI 出现虚假完成态。
**来源维度**:F11-dto-serde

### F-025 [MEDIUM|CONFIRMED] `frontend/src/stores/usePipelineStore.ts:507`
**标题**:moveNode 不 pushUndo 不 markDirty,且 isDirty 字段零消费者
**证据链(claim)**:moveNode 仅 `set((s) => { const node = s.nodes.find((n) => n.id === id); if (node) node.position = pos; });` —— 与 addNode/removeNode/updateNodeParams 均先 `_get().pushUndo()` 再 `markDirty()` 的既有约定不符(PipelineEditor.tsx:194 每次拖拽都会触发);同时 useAppStore.isDirty 全仓库 grep 只有 usePipelineStore 的 markDirty/markClean 写入,无任何组件读取(无未保存提示、无自动保存)。
**失败场景**:用户拖拽节点调整布局后直接关闭应用(或切走) → 位置变更未入 undo 栈(拖拽后 Ctrl+Z 无效)、isDirty 恒 false 且无消费方 → 无任何未保存警告,位置修改静默丢失
**来源维度**:F02-stores

### F-026 [MEDIUM|CONFIRMED] `frontend/src/types/image.ts:6`
**标题**:FileEntry 声明后端不存在的必填字段 name/image_info/has_override
**证据链(claim)**:前端 FileEntry 声明 `name: string`(必填)、`image_info?: ImageInfo`、`has_override?: boolean`(行 6/15/18);后端 imgcore_state::FileEntry 仅 `{ id, path, size, mtime, rating, color_label, tags }`(crates/imgcore-state/src/library.rs:9-20),从未序列化 name/image_info/has_override。has_override 全仓库只读不写,仅 ImageCard.tsx:258 消费。
**失败场景**:files_list 返回的每张图 file.image_info 恒 undefined → ImageCard 元信息行(行 228-231)永远显示 'Loading...' 而不显示尺寸;用户对某图设置 override 后 ImageCard 的 override 指示点(行 258-259)永不出现,覆盖状态无任何可视反馈
**来源维度**:F06-types

### F-027 [MEDIUM|CONFIRMED] `scripts/check-ipc-contract.sh:1`
**标题**:IPC 契约脚本未被 CI/check.sh 调用,门禁形同虚设
**证据链(claim)**:全仓库 grep 仅 docs/dev/verification.md(第 97 行列为验收门禁第 5 步 `bash scripts/check-ipc-contract.sh`)等文档提及;check.sh 的 STEPS 数组(第 22-31 行)不含该项,Makefile.toml 与全部 10 个 workflow 均未调用 → 该脚本只存在于文档,CI 从不执行。
**失败场景**:前端把 invoke 命令名改回点分(system.ping)或后端 handler 改名/删除 → 无任何自动化信号,command-not-found 回归(本脚本要防的 Task 11 事故)静默通过 CI,线上全部 IPC 调用失败时才暴露。
**来源维度**:F29-ci-scripts

### F-028 [LOW|PLAUSIBLE] `crates/imgcore-dag/src/graph.rs:37`
**标题**:Graph 序列化跳过 inner/op/cached，序列化即静默丢失全部边与算子
**证据链(claim)**:Graph `#[derive(Serialize)]` 且 `#[serde(skip)] pub(crate) inner: DiGraph`（37-38 行），NodeDescriptor 同样 skip op 与 cached（node.rs:17/23）→ 序列化产物仅含 {nodes: {id: {id, dirty, last_good_params}}, next_node}，且无 Deserialize 实现，无法往返
**失败场景**:任何调用方对 Graph 执行 serde_json 序列化（保存/传输/快照）得到的是丢失全部边、算子和缓存的残缺 JSON，静默无损提示——与 persistence.rs 的 PersistedGraph 双轨并存，极易误用
**来源维度**:F20-dag-schema

### F-029 [LOW|CONFIRMED] `crates/imgcore-dag/src/node.rs:25`
**标题**:last_good_params 声明为参数快照字段但全仓库从未写入
**证据链(claim)**:字段文档宣称 "Snapshot of parameters from the last successful evaluation"（node.rs:24-25）用于 undo/redo 支持（node.rs:9-11），但 grep 证实除定义处外全仓库无任何赋值/读取，恒为 None
**失败场景**:任何依赖该字段（如按文档实现参数撤销快照）的代码读到的永远是 None，undo 参数回滚无法基于该字段工作，属于文档规格规定但未实现
**来源维度**:F20-dag-schema

### F-030 [LOW|CONFIRMED] `crates/imgcore-tui/src/events.rs:15`
**标题**:AppEvent::BatchProgress 变体与 ErrorPayload 从未构造，类型层事件契约失效
**证据链(claim)**:main.rs:59-75 用手写 `serde_json::json!` 拼 batch_progress 载荷而不用 `AppEvent::BatchProgress`（grep 确认该变体无任何构造点）；ErrorPayload（events.rs:58-64）同样无人使用。events.rs 里带 #[serde(tag="kind")] 的枚举本应是发射侧唯一契约，实际只有 PreviewUpdated 与 LogEntry 走它。
**失败场景**:开发者按 events.rs 枚举修改 batch_progress 契约（如给 stages 加字段、加 batch_state 枚举）时，真实载荷（main.rs 的 json!）不会随类型改变，编译零告警（变体未用不报错），契约漂移只能靠 E2E 在运行时才能暴露；后端类型系统对真实事件载荷完全失守。
**来源维度**:F10-event-contract

### F-031 [LOW|CONFIRMED] `frontend/e2e/specs/09-degradation.spec.ts:126`
**标题**:09 无冻结测试断言恒真,不测响应性
**证据链(claim)**:「no UI freeze during batch processing」只断言 `expectVisible(page, SEL.titlebar, 10_000)` 与 statusBar 可见（第 126-127 行）——titlebar/statusBar 是常驻 chrome，任何视图、任何时刻都可见；且 06-batch 注释明载 'batch_start IPC 同步跑完'，批次在断言开始前已完成，不存在处理中窗口；无任何交互/计时/轮询响应性测量，测试名承诺的 'no freeze' 与断言内容无关。
**失败场景**:即使 UI 主线程在批处理期间完全卡死（渲染循环停止），DOM 中 titlebar/statusBar 元素仍存在且 displayed 为真，三条断言照常通过；该测试对冻结回归零检出能力。
**来源维度**:F25-e2e-specs

### F-032 [LOW|CONFIRMED] `frontend/src/api/presets.ts:24`
**标题**:presets_save/presets_get 与后端 Preset 形状错配：缺 metadata、created_at 层级不对
**证据链(claim)**:前端 Preset 声明 "{ id, name, description?, graph, created_at, modified_at }"（presets.ts:12-19），presets_save 发送顶层 description/created_at/modified_at 且 graph 无 format_version；后端 Preset 为 "pub struct Preset { id, name, graph: PersistedGraph, metadata: PresetMetadata }"（crates/imgcore-state/src/preset.rs:7-12），metadata 无 serde default，graph.format_version 必填。
**失败场景**:调用 presetsApi.save(preset) → 后端 serde 报 missing field `metadata`（先于 graph 校验）→ 保存必然失败；presetsApi.get 返回 {id,name,graph,metadata:{created_at,...}}，前端读取 preset.created_at/preset.description 得到 undefined。当前无前端调用点（未接线死 API），但契约已确定错配。
**来源维度**:F11-dto-serde

### F-033 [LOW|CONFIRMED] `frontend/src/components/info/InfoPanel.tsx:68`
**标题**:metadata 请求无取消标志，快切文件时旧响应覆盖新选择
**证据链(claim)**:effect 内 `filesApi.metadata(selectedFileId).then(setMetadata).catch(...)`（line 68-71）没有 HistogramView 那样的 `cancelled` 守卫，快速切换 selectedFileId 时在途 promise 仍会 setMetadata。
**失败场景**:先点文件 A 再快速点文件 B：metadata(B) 先返回显示 B 的信息，随后 metadata(A) 返回覆盖 → InfoPanel 显示 A 的 EXIF/直方图/评分而左侧选中的是 B；预览图 `tauri://localhost/image/${metadata.file_id}` 也跟着错位。
**来源维度**:F01-react-hooks

### F-034 [LOW|CONFIRMED] `frontend/src/stores/useBatchStore.ts:302`
**标题**:batch store V2 logs 字段与整个 V1 批处理子系统零消费者(死状态)
**证据链(claim)**:startBatchV2/pauseBatchV2/resumeBatchV2/cancelBatchV2/retryItems/addLog 每次都在 `set((s) => { s.logs = [...s.logs.slice(-999), entry]; })` 维护 logs,但全仓库无任何组件订阅 `useBatchStore((s) => s.logs)`;BatchLog.tsx:6 注释自证 '实际渲染统一日志组件 LogView(数据源为 useLogStore)',后端 batch_progress 日志也只经 useLogStore.addMany(第 384-388 行)进入统一日志。V1 的 jobs/createJob/addToQueue/startBatch/pauseBatch/cancelBatch/retryFailed/getJobProgress/logEntries 同样只有测试引用。
**失败场景**:两条平行日志数组(useLogStore.logs 含前后端全部条目,useBatchStore.logs 仅前端条目)持续双写但后者无人消费——任何后续开发按契约读 s.logs 都会发现后端批处理日志缺失;每次批处理操作还要多一次冗余 set 触发无关组件重渲染(如订阅整个 store 的组件)
**来源维度**:F02-stores

### F-035 [LOW|CONFIRMED] `frontend/src/types/api.ts:103`
**标题**:DiagnosticsInfo.recent_logs 引用错误 LogEntry 形状(ts vs timestamp)
**证据链(claim)**:api.ts:1 `import type { LogEntry } from './pipeline'` 引入的是 pipeline.ts:102-107 的复制品 `{ timestamp: number; level: string; node_id?: string; message: string }`;而后端 system_diagnostics 返回 `wrapper.0.log_buffer.recent(50)`(system.rs:82),真实形状为 log_buffer.rs:24-35 的 `{ ts, level, code, message, batch_id, file_id, execution_id, node_id, duration_ms }`。字段名 timestamp≠ts、缺少 code/ids,属类型复制粘贴漂移。
**失败场景**:一旦 diagnostics 面板消费 recent_logs:entry.timestamp 恒 undefined(真实字段名是 ts),按 code 过滤日志的界面全部失效;当前无调用点使缺陷潜伏,属随时引爆的类型地雷
**来源维度**:F06-types

### F-036 [LOW|CONFIRMED] `frontend/src/types/pipeline.ts:102`
**标题**:pipeline_logs 返回字段 ts/code 与前端 LogEntry 的 timestamp 契约不符
**证据链(claim)**:pipeline_logs 返回后端 LogEntry："pub struct LogEntry { ts, level, code, message, batch_id, file_id, execution_id, node_id, duration_ms }"（crates/imgcore-tui/src/log_buffer.rs:24-35），而 pipelineApi.logs 声明为 types/pipeline.ts 的 LogEntry："{ timestamp, level, node_id?, message }"（:102-107）——ts≠timestamp、缺少 code。
**失败场景**:消费 pipelineApi.logs() 结果的代码读取 entry.timestamp/entry.code 得到 undefined、时间列不显示；当前无组件调用点（getLogs 仅定义于 store），契约已错配，一旦接线即错。
**来源维度**:F11-dto-serde

## 附录组 P2 死代码与功能未接线 — 55 条

### F-037 [HIGH|CONFIRMED] `crates/imgcore-plugin/src/loader.rs:35`
**标题**:插件子系统完全未接线：无任何生产代码调用 loader/lifecycle/registry
**证据链(claim)**:imgcore-plugin 是唯一未被生产代码依赖的 crate：workspace 中仅 crates/imgcore-test-utils/Cargo.toml:19 依赖它。全仓库 grep 确认 LoadedPlugin::load、PluginRegistry、call_init/call_fini/call_configure、SYM_REGISTER_NODES、PluginOpOutput 的调用点只存在于 imgcore-plugin 自身与测试中；loader.rs 的 load()（含 dlopen、ABI 符号校验）在运行时从不被调用，宿主从不调用 imgcore_register_nodes（abi.rs:9 的 SYM_REGISTER_NODES 无任何宿主侧调用点），示例插件（edge_detect/blur/hue_shift）的 .so 永远无法被加载注册进 imgcore-ops-sdk 的 OpRegistry（tasks/batch.rs:62 只 register_all 内置算子）。system.rs:67-73 的 loaded_plugins 实际只是内置算子 id 列表。docs/backend/plugin.md 承诺的 PluginManager/发现/热加载/沙箱全部不存在。
**失败场景**:用户按文档安装插件（或运行 examples/plugins 编译产物）后启动应用：插件从不被扫描/加载，operators_list 中不会出现任何插件算子，system_diagnostics.loaded_plugins 只返回内置 image.* 算子 id；插件功能整体不可用，且无任何错误提示。
**来源维度**:F22-plugin-sdk-tasks

### F-038 [HIGH|CONFIRMED] `crates/imgcore-tui/src/main.rs:23`
**标题**:启动流程从不调用 AppStateHandle::load()，重启后全部持久化数据丢失
**证据链(claim)**:main.rs 启动仅 `let mut handle = imgcore_tui::AppStateHandle::new(state_path); ... handle.start_auto_save();`，全 crate 内 `AppStateHandle::load()`（state.rs:95-99，内部调 persister.load()）零调用点（grep 仅命中定义处）。而 commands.md presets_save 声称“重启后经 presets_list 可见（CP10 持久化证据）”，docs/backend/state.md 声称“应用重启后恢复工作现场”；verification.md CP10 仅以“磁盘 imgcore-state.json 断言”替代真实重启验证（偏差 6），e2e_commands.rs 的 test_app_state_persistence 也只断言 save 写文件，均掩盖此缺陷。
**失败场景**:用户导入文件/保存预设/改设置 → 退出 → 重启：AppState 全新默认值，files_list/presets_list/settings_get 全空；随后任一写命令 save() 以空状态覆盖 imgcore-state.json，旧数据永久丢失。
**来源维度**:F32-api-backend-docs-gap

### F-039 [HIGH|CONFIRMED] `crates/imgcore-tui/src/state.rs:96`
**标题**:AppStateHandle::load() 全仓库无调用者，持久化只写不读
**证据链(claim)**:state.rs:95-99 定义了 `pub async fn load(&self) { let loaded = self.persister.load().await?; *self.state.write() = loaded; }`，但 grep 全仓库仅此一处定义，无任何调用者；main.rs:21-29 启动序列 `let mut handle = AppStateHandle::new(state_path); handle.log_buffer = ...; handle.start_auto_save();` 只建空态 `AppState::new()`（state.rs:59）并从不在启动时 load。所有命令（pipeline_set_graph、files_add、settings_set、schedule_batch 等）都写 persister.save()，但没有一条路径读回。batch.rs:531-532 注释明确设计预期重启恢复（"F2：重试计数必须持久化——否则重启后归零"）。
**失败场景**:用户添加 100 张照片、保存预设、设置参数后重启应用：imgcore-state.json 虽被写入，但启动时内存态仍是空 AppState，library/presets/settings/active_pipeline/batch_history 全部回到默认——每次重启等价于全部持久化数据丢失。
**来源维度**:F16-state-main-log

### F-040 [HIGH|CONFIRMED] `frontend/src/App.tsx:103`
**标题**:loadGraph/loadPipeline 前端无调用点,重启后编辑器恒空
**证据链(claim)**:init effect 只执行 `loadFiles()/loadPlugins()/loadCategories()/pingBackend()/loadSystemInfo()`,全前端 grep 确认 loadGraph、loadPipeline、savePipelineAs、execute 除 store 定义外无任何 UI 调用点;usePipelineStore.loadGraph(243-256)的 catch 还把一切错误(含后端不可用)统一吞为 `console.warn('No saved pipeline found, starting fresh')`。后端 active_pipeline 已有持久化图,但重启后编辑器空白,且 BatchView 执行仍用后端图,编辑器所见与后端执行不一致。
**失败场景**:用户搭建管线 Ctrl+S 保存 → 重启应用 → 编辑器空无一物,已保存的管线不在画布显示(execute/批处理却仍按后端旧图执行),用户以为作品丢失;Validate 按钮 `handleValidate` 丢弃 ValidationResult,点击也无任何反馈。
**来源维度**:F05-async-errors

### F-041 [HIGH|CONFIRMED] `frontend/src/stores/usePipelineStore.ts:243`
**标题**:loadGraph/loadPipeline 全应用零调用,已保存管线永不恢复
**证据链(claim)**:loadGraph 定义了 `const graph = await pipelineApi.getGraph(); set((s) => { s.nodes = graph.nodes; ... })` 但全仓库 grep 无任何组件/初始化代码调用它(唯一命中是 BatchControls.tsx:81 的注释);App.tsx 初始化 useEffect 只调用 loadFiles/loadPlugins/loadCategories/pingBackend/loadSystemInfo。loadPipeline(第 295 行)同样零调用,故 `pipelineId` 永远为 null,startBatchV2 永远传空串。
**失败场景**:用户 Ctrl+S 保存管线后重启应用 → 编辑器恒为空画布(loadGraph 从未执行);若用户在空画布上再按 Ctrl+S → saveGraph 将空 nodes/edges 覆盖写回后端,已保存管线被清空;同时 sendToBatch/BatchControls 注释声称 'loadPipeline 后非空' 的 pipelineId 实际上永为 null,批处理始终走 nil-UUID 派生路径
**来源维度**:F02-stores

### F-042 [MEDIUM|CONFIRMED] `.github/workflows/fuzz.yml:11`
**标题**:fuzz CI 只跑 12 个 target 中的 9 个,三个 target 从不被调度
**证据链(claim)**:fuzz/Cargo.toml 声明了 12 个 `[[bin]]`(schema_parser 至 preset_serde),fuzz/fuzz_targets/ 下 12 个文件齐全,但 .github/workflows/fuzz.yml 只有 9 个 `cargo fuzz run` 步骤(至 cube_lut_parser 为止),batch_executor、app_state_persistence、preset_serde 三个 target 在每日/手动 CI 中从不执行;scripts/test.sh fuzz(第 45 行)也只跑 schema_parser 一个。
**失败场景**:batch_executor/app_state_persistence/preset_serde 对应代码路径(批处理调度、状态持久化、preset 序列化)的崩溃与内存错误永远不会被 fuzz 发现,日调度空转 25% 的声明的靶位
**来源维度**:F30-deps-config

### F-043 [MEDIUM|CONFIRMED] `crates/imgcore-buffer/src/icc.rs:56`
**标题**:IccProfile::deserialize 不解析 ICC,lcms2 实装悬空
**证据链(claim)**:deserialize 只做 `if bytes.is_empty() { Err }` 后 `Ok(Self { tag: _tag, bytes: bytes.to_vec() })`,注释 '实际 lcms2 解析在 SP2 task 实现(T11 之后接 lcms2)';SP2 已落地 lcms2(imgcore-color IccTransform,commit 22f38f7e)但 IccTransform 全库零引用,imgcore-buffer 的 ICC 仍是字节透明回传,SP2 设计文档声称的 'IccProfile 实装' 未实现。
**失败场景**:任何依赖 ICC 解析的路径(色彩空间转换、ICC 嵌入导出)得到未解析的字节 blob;serialize 空 profile 直接报错,RAW/JPEG 内嵌 ICC 永远无法被解释
**来源维度**:F33-lazy-scan

### F-044 [MEDIUM|CONFIRMED] `crates/imgcore-io/src/writers/standard.rs:75`
**标题**:quality 参数 i64→u8 截断且 progressive/compression 参数死代码
**证据链(claim)**:`let quality = params.get("quality").and_then(|v| v.as_i64()).unwrap_or(92) as u8;`（standard.rs:75）无范围校验直接截断；`let _progressive = params.get("progressive").and_then(|v| v.as_bool()).unwrap_or(false);`（standard.rs:76-79）解析后丢弃；schema.rs:21 声明的 "compression" 参数从未读取。且 CodecRegistry::write 硬编码传 `&serde_json::json!({})`（registry.rs:56），使 quality 机制在注册表路径下完全失效。
**失败场景**:调用方（绕过 registry 直用 writer，或未来接线 params）传 quality=256 → as u8 得 0，JPEG 输出极端画质损坏；quality=300 → 44（静默变成低质量）；UI 中设置 progressive/compression 选项不产生任何效果。
**来源维度**:F21-io-meta-thumb-color

### F-045 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/contrast.rs:53`
**标题**:set_params 从不执行 schema 校验(SchemaError 恒不可达)
**证据链(claim)**:所有内置算子的 set_params 均为 `self.params = params; Ok(())`(本文件第 51-54 行),schema 中的 minimum/maximum/minItems 约束(levels black<white、ev∈[-10,10]、tone_curve 值∈[0,1] 且 minItems 2、crop width≥1)在运行期无任何强制执行;executor(build_graph_from_persisted, execution.rs:95)直接调用 set_params 而不校验。
**失败场景**:YAML/API 传入 black_point=-0.5、curve_r=[0.0] 或 width=0 等非法参数均被接受执行,产生 alpha 污染、全黑图像或 ZeroDimension 失败等错误输出,而不是可定位的 ParamError。
**来源维度**:F19-ops-builtin

### F-046 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/white_balance.rs:73`
**标题**:tint 参数被读取但从未使用(恒无效果)
**证据链(claim)**:`let _tint = self.params["tint"].as_f64().unwrap_or(0.0) as f32;` — tint 被读入后即丢弃,后续计算只使用 temp:`let r_mult = 1.0 + (temp - 6500.0) / 3500.0 * 0.1; let g_mult = 1.0; let b_mult = 1.0 - (temp - 6500.0) / 3500.0 * 0.1;`。而 process 文档声称"基于色温与色调参数调整白平衡",schema(white_balance_schema)也声明 tint ∈ [-100,100]。
**失败场景**:设置 tint=+100 或 -100 时输出与 tint=0 完全相同,UI 的色调滑块为死控件,算子的"色调"功能不存在。
**来源维度**:F19-ops-builtin

### F-047 [MEDIUM|PLAUSIBLE] `crates/imgcore-plugin/src/descriptor.rs:86`
**标题**:process FFI 无输入图像通道，示例插件从不写 PluginOpOutput
**证据链(claim)**:PluginNodeDescriptor::process 签名为 `process: extern "C" fn(ctx, host: *const HostApiV1, output: *mut PluginOpOutput) -> i32`（descriptor.rs:86-90），没有输入图像指针——插件节点无法接收 DAG 上游图像，即使被注册也不能参与图像流水线。同时全部示例插件的 process 是 stub：edge_detect/src/lib.rs:85-94 `process_edge` 仅判空 ctx 后 `return 0`，`_output` 参数完全未使用；blur/src/lib.rs:85-94 与 hue_shift 的 process_dummy 相同。宿主一旦调用 process 并读取 output.pixels/width 等字段，读到的将是未初始化内存（UB）。
**失败场景**:宿主接线后调用 process 并读取 PluginOpOutput.pixels 指针与尺寸字段渲染/拷贝输出：示例插件返回 0（成功）但从未写 output，宿主读到未初始化内存，产生垃圾图像或崩溃；且任何插件算子都拿不到输入图像，无法实现过滤/变换功能。
**来源维度**:F22-plugin-sdk-tasks

### F-048 [MEDIUM|CONFIRMED] `crates/imgcore-plugin/src/manifest.rs:45`
**标题**:entry_point 解析后从未使用；loader 不校验注册符号；provides 不被消费
**证据链(claim)**:manifest.rs:44-45 定义 `entry_point`（默认 "imgcore_register_nodes"）但全仓库除测试断言外无读取点；loader.rs:61-70 只 get b"imgcore_plugin_abi_version\0" 校验 ABI 符号，从不校验/调用注册符号（lifecycle.rs:16/36 也硬编码 b"imgcore_plugin_init\0" 等字面量）；manifest.provides（manifest.rs:52）声明的能力从不与注册节点核对（示例清单 provides 为 [] 却注册了 edge_detect.filter 等节点，无任何一致性检查）。
**失败场景**:插件 manifest 声明自定义 entry_point 或 .so 缺少 imgcore_register_nodes：load() 仍返回 Ok（仅校验 ABI 版本符号），插件被标记为已加载但无任何算子可用，静默失败无错误；声明 provides 的算子若未实际注册也不报错。
**来源维度**:F22-plugin-sdk-tasks

### F-049 [MEDIUM|CONFIRMED] `crates/imgcore-thumb/src/cache.rs:34`
**标题**:缩略图缓存 budget_bytes 从不约束总量，仅拒绝单图超预算
**证据链(claim)**:put 里 `let bytes = image.len() * std::mem::size_of::<f32>(); if bytes > self.budget_bytes { return Err(ThumbError::OutOfMemory(bytes)) }`（cache.rs:33-37）——预算只用于拒绝单张超过整个预算的图像，总占用不受限；LRU 容量硬编码 1024 条（cache.rs:21），ThumbnailSize::Large=1024px（size.rs:18）单图 16MB → 总量可达 16GB；used_bytes()（cache.rs:54-56）存在但从不参与逐出。
**失败场景**:AppStateHandle::new 传 100MB 预算（state.rs:60）形同虚设：前端一旦请求 large 尺寸，1024 项上限可累积 16GB；任何单图 100MB+（大图 Large）直接让 get_or_generate 整链报 OutOfMemory，缩略图失败
**来源维度**:F24-perf-mem

### F-050 [MEDIUM|CONFIRMED] `crates/imgcore-thumb/src/generate.rs:44`
**标题**:EXIF 方向从未被读取,竖拍照片缩略图始终横向
**证据链(claim)**:`let orientation = meta.orientation;`（generate.rs:44）依赖调用方传入非默认 orientation，但全仓库唯一调用点 imgcore-tui/src/commands/files.rs:154 传的是 `let meta = MetaDataBag::new();`（恒空 bag，Orientation 默认 Identity）；grep 证实 `metadata::exif::read_exif`（imgcore-io/src/metadata/exif.rs:7）在 TUI/state/io 中无任何调用者，`set_orientation` 亦无生产调用。apply_orientation 的 8 向支持（generate.rs:81-102）实际全部不可达。
**失败场景**:手机竖拍照片（EXIF Orientation=6，需要 Rotate90）→ 缩略图列表直接以横向显示，用户看到侧躺的照片；解码管线（standard.rs:83 返回空 MetaDataBag）同样不应用方向。
**来源维度**:F21-io-meta-thumb-color

### F-051 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/batch.rs:163`
**标题**:batch 参数 concurrency/retry_count/retry_delay_sec/on_error 被解析校验但从未使用
**证据链(claim)**:params_from_input(batch.rs:35-52)解析并持久化四个参数,但 schedule_batch 第 163-166 行调用 `batch_scheduler.run(batch_id, preset_arc, paths)`——run() 签名(crates/imgcore-tasks/src/batch.rs:130-135)根本不含参数,调度永远用 rayon 默认并发、无自动重试/延迟/on_error 策略;真正的重试上限是 batch_retry 里硬编码的 `retries >= 3`(batch.rs:498),与 retry_count 参数无关。
**失败场景**:用户在批处理设置里配置 concurrency=1、retry_count=0、on_error=stop 并启动 → 实际以默认并发 4 并行执行、失败项可无限重试、on_error 无效,设置界面显示的值与真实行为完全不符。
**来源维度**:F23-security

### F-052 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:23`
**标题**:add_path_to_library 从不 stat 文件：size 恒 0、mtime 恒 now、不去重不校验存在
**证据链(claim)**:`FileEntry { id: Uuid::new_v4(), path: path.to_path_buf(), size: 0, mtime: chrono::Utc::now().timestamp(), ... }` —— 路径参数被忽略（从不 fs::metadata 取真实大小/mtime），files_add 对任意字符串路径（不存在、目录、重复）都返回 Ok 入库。
**失败场景**:files_add 传入不存在路径 /tmp/ghost.png → 返回 Ok 且成功持久化，图库中出现幽灵条目；同一文件添加两次生成两条重复记录；files_metadata 中 size 恒为 0 误导用户。
**来源维度**:F18-error-handling

### F-053 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:154`
**标题**:缩略图恒传空 MetaDataBag，EXIF 方向处理成死代码
**证据链(claim)**:files.rs:154 `let meta = MetaDataBag::new();` 后 `get_or_generate(id, &path, thumb_size, &meta)`——MetaDataBag::default() 的 orientation 恒为 Identity（bag.rs:39-41；orientation.rs `#[default] Identity`）；generate.rs:44-45 `let orientation = meta.orientation; let img = apply_orientation(img, orientation);` 恒为 no-op，generate.rs:81-102 全部 8 种方向变换不可达；io 各 reader 也不填充 orientation（readers/standard.rs 无 orientation 处理）。
**失败场景**:导入竖拍手机照片（EXIF orientation 6/8）后，胶片条缩略图恒被旋转 90° 侧放，与 files_read 主视图不一致；apply_orientation 全套实现为不可达死代码。
**来源维度**:F14-files-groups

### F-054 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/pipeline.rs:580`
**标题**:execution_id 从不校验:过期结果覆盖新执行状态
**证据链(claim)**:pipeline_execute/preview_request 共用 pipeline_state 但完成回调(preview.rs:104-121、pipeline.rs:580-591)写 ps.state/ps.error_summary 前从不检查 `ps.execution_id == 自己的 id`;preview_request 会在 pipeline_execute 运行中覆写 execution_id(preview.rs:77 `ps.execution_id = Some(render_id);`),而 pipeline_logs 按此过滤(pipeline.rs:721 `let execution_id = wrapper.0.pipeline_state.read().execution_id;`)。
**失败场景**:pipeline_execute(eid1)运行中用户触发 preview(rid2):ps.execution_id 被改写为 rid2;eid1 任务随后失败 → ps.state='error' 覆盖预览的正常状态;pipeline_logs 此刻返回 rid2 的日志而非 eid1 的;两条并发执行时先完成者写入的终态被后完成者覆盖,UI 显示的永远是最晚完成的执行结果而非最新发起的执行——无 generation 校验的过期结果覆盖。
**来源维度**:F17-concurrency

### F-055 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/system.rs:96`
**标题**:system_geocode 恒返回 not_implemented，_req 参数从未使用
**证据链(claim)**:`pub async fn system_geocode(_req: GeocodeRequest) -> ApiResult<serde_json::Value> { Err(api_err!("not_implemented", "geocode requires GPS API key configuration")) }`（system.rs:96-101）——参数下划线前缀未使用，无论请求 mode/lat/address 或 settings 中是否已配置 gps_api_keys，恒返回错误；前端已接线 `geocode: (req: GeocodeRequest) => api.invoke('system_geocode', { req })`（frontend/src/api/system.ts:15）。
**失败场景**:任何调用 systemApi.geocode（如地址→坐标、坐标→地址）的 UI 流程：必然收到 not_implemented 错误，功能恒不可用——即使 GPS API key 已配置，错误消息中的『requires GPS API key』也是误导。
**来源维度**:F09-invoke-contract

### F-056 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/events.rs:37`
**标题**:AppEvent 五个变体零发射点：前端 onThumbnailReady/onSettingsChanged 等永不触发
**证据链(claim)**:events.rs 定义了 ThumbnailReady/LogError/StateChanged/SettingsChanged/BatchProgress 五个变体（events.rs:37-55），但全仓 grep 显示实际发射仅两处：log_buffer.rs:268 的 LogEntry 与 state.rs:150 的 PreviewUpdated；batch 进度在 main.rs:60-80 用内联 json 发射而非 AppEvent::BatchProgress。前端 App.tsx:74-78 为这五个事件注册的 handler（含 onSettingsChanged→loadSettings）永远不会被调用。
**失败场景**:settings_set 成功后后端不发射 SettingsChanged，任何依赖事件刷新的设置监听器（useSettingsStore.onSettingsChanged→loadSettings）保持陈旧值；缩略图/状态变更类前端逻辑全部成为死代码，事件契约与实际发射点不一致。
**来源维度**:F15-preview-ops-rest

### F-057 [MEDIUM|CONFIRMED] `frontend/e2e/global-setup.ts:110`
**标题**:global-setup 无进程错误/退出监听;native driver 无就绪检查且端口无人使用
**证据链(claim)**:第 110-149 行 driver、nativeDriverProc、app 三个 spawn 均只挂 stdout/stderr 的 data 监听,没有任何 `on('error')`/`on('exit')`(grep 仅第 62 行 socket 层 error);native driver 就绪仅靠第 130 行固定 `await new Promise((r) => setTimeout(r, 1500))` 睡眠,无 TCP 就绪检查;而 webdriver/adapter.ts:464 只连接 :4444,手动启动的 WebKitWebDriver(nativeDriverPort)没有任何测试或代码连接——死接线进程。
**失败场景**:app 启动即崩溃(缺动态库/ENOENT)→ setup 无感知仍写 .e2e-state.json → 全部 spec 以'无法创建 tauri-driver 会话'式费解错误失败;WebKitWebDriver 二进制缺失时 spawn 的 'error' 事件无处理 → 全局 setup 进程抛未捕获异常;driver 崩溃但 4444 被陈旧进程占住时 waitForDriver 误判就绪,测试 attach 到陈旧会话。
**来源维度**:F26-e2e-infra

### F-058 [MEDIUM|CONFIRMED] `frontend/e2e/monitors/EventStallMonitor.ts:20`
**标题**:M8 EventStallMonitor 与真实日志流格式不匹配,永不触发
**证据链(claim)**:触发条件是 `if (latest?.kind === 'batch_progress' && latest.state === 'running')`(第 20 行),但 __E2E_LOG_STREAM 只接收 useLogStore 的 LogEntry(`{ts,source,level,code,message}`)(src/stores/useLogStore.ts:16-24),带 kind/state/done 的 batch_progress 载荷只经 app_event 监听器分发(src/api/events.ts:29-30),从不入流;LogEntry 无 kind 字段 → 条件恒假 → else 分支每 1s 重置 `this.lastSeen = null`,停滞检测永不触发。12-watchdog-self.spec.ts:54-65 自测注入的是前端永不产生的伪造条目 `{kind:'batch_progress',state:'running',done:1,...}`,自测通过仅因直接 push 了该契约外事件。
**失败场景**:批处理中途卡死(done 不再推进)→ 武装实例 M8 无任何反应,测试继续等待直至 vitest 60s 兜底,批处理挂起无人报警;真实流中 `e.code?.startsWith('batch_')` 匹配到的反而是前端 timeline 码(batch_started/batch_cancelled 等),latest 选取也错误。
**来源维度**:F26-e2e-infra

### F-059 [MEDIUM|CONFIRMED] `frontend/e2e/watchdog/DOMMonitor.ts:38`
**标题**:M4 DOMMonitor 告警桥依赖 no-op 的 exposeFunction,永不触发
**证据链(claim)**:第 38 行 `await page.exposeFunction('__watchdog_dom_alert', ...)` 依赖 adapter.ts:426-429 的 no-op `async exposeFunction(_name, _fn) {}`;页面侧监听器(第 48 行)调用 `window.__watchdog_dom_alert(detail)`,该函数永未定义 → 页面内抛 TypeError,`this.trigger` 永远执行不到。adapter 头注自认:'exposeFunction 为 no-op……DOMMonitor 的 MutationObserver 仍注入,只是告警回调成为页面内空操作'。MutationObserver 检测到 data-error-boundary/alertdialog/错误元素也无效。
**失败场景**:React Error Boundary 或意外 alertdialog 挂载 → MutationObserver 派发 __watchdog_alert → 页面内调用 undefined 函数抛错被吞 → 无任何告警记录、无 terminate,测试照常通过,降级/边界错误完全不可观测。
**来源维度**:F26-e2e-infra

### F-060 [MEDIUM|CONFIRMED] `frontend/src/App.tsx:125`
**标题**:Ctrl+B 快捷键空 handler（未接线控件）
**证据链(claim)**:绑定为 `{ key: 'b', ctrl: true, handler: () => { /* toggle filmstrip — will be wired later */ }, description: 'Toggle Filmstrip' }` — 空实现；SP4 验收清单声称“Keyboard shortcuts registered (24+ bindings)”，实际 App.tsx 仅注册 11 个绑定且其一为空操作。
**失败场景**:用户按 Ctrl+B 期望切换胶片条显示，无任何响应；验收清单声称的 24+ 快捷键与代码实际数量不符。
**来源维度**:F32-api-backend-docs-gap

### F-061 [MEDIUM|CONFIRMED] `frontend/src/App.tsx:131`
**标题**:文档快捷键大批未绑定：Ctrl+\、F6/Shift+F6、Ctrl+=/-/0、Ctrl+D/L/O；Ctrl+A 绑定为选文件而非选节点
**证据链(claim)**:layout-design.md §9.1 规定的全局快捷键 `Ctrl+\`、`F6/Shift+F6`、`Ctrl+=/-/0` 在 useKeyboard 绑定清单（第 123-155 行）中不存在；pipeline-editor.md '快捷键' 规定的 Ctrl+D（复制）、Ctrl+L（自动布局）、Ctrl+O（加载预设）同样未绑定；而 Ctrl+A 被实现为 `files.forEach((f, i) => useAppStore.getState().selectFile(f.id, i > 0))`（第 131-134 行）——pipeline-editor.md 规定 Ctrl+A 为'全选所有节点'。PipelineToolbar 的按钮 title 还承诺 'Copy (Ctrl+C)'、'Duplicate (Ctrl+D)'（PipelineToolbar.tsx:102、110），这些快捷键实际均未注册。
**失败场景**:Develop 模式按下 Ctrl+D 期望复制选中节点 → 无任何反应（按钮 title 承诺的快捷键不存在）；按下 Ctrl+A 期望框选全部节点 → 实际选中 Filmstrip 全部文件并触发预览切换；Ctrl+L 自动布局（dag-editor-design §3.1 工具栏规格）、Ctrl+\ 折叠面板均无响应。
**来源维度**:F07-ux-docs

### F-062 [MEDIUM|CONFIRMED] `frontend/src/App.tsx:153`
**标题**:Ctrl+, 派发 imgcore:open-settings 但全仓无监听者
**证据链(claim)**:第 153 行 `window.dispatchEvent(new CustomEvent('imgcore:open-settings'))` 是全局唯一出现 'imgcore:open-settings' 的位置（grep 全仓仅此一处），TitleBar 的 settingsOpen 状态由自身按钮 onClick 控制（TitleBar.tsx:169），没有任何组件监听该事件。
**失败场景**:用户按下 Ctrl+, → 事件被派发到 window 后无人消费 → 设置对话框（SettingsDialog）不会打开，快捷键完全失效；同时事件在 React 树外派发，后续也无重连路径。
**来源维度**:F07-ux-docs

### F-063 [MEDIUM|CONFIRMED] `frontend/src/api/events.ts:35`
**标题**:前端注册 4 个后端从不发射的事件分支：死接线
**证据链(claim)**:events.ts:35-62 为 thumbnail_ready/log_error/state_changed/settings_changed 注册处理臂,但全代码库对 'app_event' 仅 3 个发射点:state.rs:148(PreviewUpdated)、main.rs:59(batch_progress)、log_buffer.rs:268(LogEntry);后端 AppEvent 枚举(events.rs:37-48)的 ThumbnailReady/LogError/StateChanged/SettingsChanged 变体无任何 emit 站点(已全库 grep 验证)。
**失败场景**:前端依赖这些事件的逻辑静默永不触发:log_error 的 console.warn 告警、settings_changed 的设置同步、state_changed 的模式刷新、thumbnail_ready 的缩略图更新全部失效;前端 types/events.ts 声明的 ThumbnailReadyPayload/LogErrorPayload 等契约与后端实际行为不符。
**来源维度**:F08-utils-infra

### F-064 [MEDIUM|CONFIRMED] `frontend/src/api/events.ts:43`
**标题**:thumbnail_ready/log_error/state_changed/settings_changed 后端从不发射，监听分支为死代码
**证据链(claim)**:后端全部 emit 调用仅 3 处：state.rs:148（preview_updated）、main.rs:59（batch_progress）、log_buffer.rs:268（log_entry）；events.rs:37-55 定义的 ThumbnailReady/LogError/StateChanged/SettingsChanged 四个变体 grep 确认无任何构造点。spec（2026-07-26-backend-api-v2-design.md:1335-1340）明确这 4 种事件为『现有 6 种（保留）』并列出各自发射源（thumbnail generator / 全局 error handler / state persister / settings setter）。
**失败场景**:App.tsx:77-78 注册的 onStateChanged/onSettingsChanged、events.ts:43-56 的 log_error 分支（useLogStore.add）、useFilmstripStore.onThumbnailReady（useFilmstripStore.ts:259）永远不会被调用：依赖持久化后 state_changed 刷新库/设置视图、依赖缩略图事件回填胶片条的逻辑全部失效，只能靠前端 invoke 后手动刷新兜底。
**来源维度**:F10-event-contract

### F-065 [MEDIUM|CONFIRMED] `frontend/src/components/batch/BatchControls.tsx:176`
**标题**:Apply to All 仅写日志不应用设置,Preset/Override 下拉恒默认值
**证据链(claim)**:Apply 按钮 onClick 只执行 `state.addLog({ level: 'info', code: 'settings_applied', message: 'Settings applied to ${count} queued items' })`(183-187 行),不修改任何队列项或参数;Preset/Override 两个 Select 固定 `value="default"`/`value="none"` 且无 onChange(152-174 行)。三者均为未接线的伪控件,与 startBatchV2 实际提交的 params(concurrency/retry_count/on_error)无关。
**失败场景**:用户把 Concurrency 改为 8 后点 'Apply to All' → 界面仅新增一条 'Settings applied to N queued items' 日志,队列项和参数无任何变化;Preset/Override 下拉永远只有单个选项无法选择。
**来源维度**:F04-components-B

### F-066 [MEDIUM|CONFIRMED] `frontend/src/components/filmstrip/FilmstripToolbar.tsx:59`
**标题**:importing 恒 false 的死状态 + Sort ▾ 按钮恒重置为升序而非切换
**证据链(claim)**:第59行 `const [importing, _setImporting] = useState(false)` 中 `_setImporting` 从未被调用,第84行 `disabled={importing}` 恒为 false;第79行 `setSort(sortBy, 'asc')` 把当前字段方向硬设为升序,而 sortBy 本来就是当前排序字段,已是升序时点击无任何变化
**失败场景**:导入大目录时按钮不进入 loading/禁用态,连点会重复弹出文件对话框;排序已为升序(默认态)时点击 Sort ▾ 列表毫无反应,按钮既不切换方向也不换字段
**来源维度**:F03-components-A

### F-067 [MEDIUM|CONFIRMED] `frontend/src/components/filmstrip/SortBar.tsx:29`
**标题**:SortBar 的 Type 排序选项在 ImageList 无对应 case,选择后排序无效
**证据链(claim)**:SortBar 第29行提供 `{ value: 'type', label: 'Type' }` 选项,而 ImageList 第102-111行排序 switch 只有 name/date/rating/size 四个 case,`sortBy==='type'` 时 `cmp` 恒为 0,列表保持原序;反之 'rating' 有实现却无选项
**失败场景**:用户在 SortBar 选择 Type 并切换方向 → 列表顺序完全不变(且无任何提示),'Type' 成为恒默认值的死选项
**来源维度**:F03-components-A

### F-068 [MEDIUM|CONFIRMED] `frontend/src/components/info/InfoPanel.tsx:89`
**标题**:死 URL：Info 面板预览图与 Before/After 原图永远加载失败
**证据链(claim)**:InfoPanel.tsx:89 `src={`tauri://localhost/image/${metadata.file_id}`}`；PreviewView.tsx:186 `const originalImageUrl = activeFileId ? `/api/files/${activeFileId}/original` : null`。对 crates/ 全仓库 grep 无任何 tauri:// 协议注册或 /api/files 路由；tauri.conf.json CSP `img-src 'self' asset: http://asset.localhost https://asset.localhost` 也不含 tauri: 协议。两处 URL 均无后端处理方。
**失败场景**:Library 模式选中照片 → Info 面板预览缩略图恒为破图；Develop 模式点击 Before/After → Before 窗格永远空白/破图（After 走 convertFileSrc 正常）
**来源维度**:F31-frontend-docs-gap

### F-069 [MEDIUM|CONFIRMED] `frontend/src/components/log/LogView.tsx:107`
**标题**:自动滚动 effect 依赖 logs.length：达到 1000 上限后永不触发，滚动冻结
**证据链(claim)**:`useEffect(() => { listRef.current.scrollTop = listRef.current.scrollHeight; }, [logs.length]);`（line 103-107）依赖数组为 `logs.length`，而 useLogStore 用 `s.logs.slice(-(MAX_LOGS - 1))`（useLogStore.ts:33）把长度恒定截在 1000。
**失败场景**:批量处理产生 ≥1000 条日志后，新日志仍不断 append（首部被截掉），logs.length 保持 1000 不再变化 → effect 不再触发 → 日志视图停留在旧位置，新条目在视口外不可见且永远不会自动滚动到底。
**来源维度**:F01-react-hooks

### F-070 [MEDIUM|CONFIRMED] `frontend/src/components/panel/ContextBar.tsx:91`
**标题**:ContextBar 分组过滤按钮写入的状态无任何消费者,且 loadGroups 从未被调用
**证据链(claim)**:第92-95行/第105-108行只调用 `setFilterMode`/`setFilterGroupId`;grep 全库确认这两个字段除 ContextBar 自身读取外零消费(ImageList 第77行只按 `activeGroupId` 过滤);另外 ContextBar 第54行读 `useAppStore.groups`(仅 loadFiles 时刷新),而 GroupChips/ImageList 读 `useFilmstripStore.groups`,其 `loadGroups` 全库无调用点,启动时为空
**失败场景**:启动后后端已有分组:ContextBar 显示分组按钮(来自 app store),但点击任何分组/All 后胶片列表毫无变化;GroupChips 处为空或只显示本次会话新建的分组;新建分组也不出现在 ContextBar 中,两处分组 UI 数据源互相矛盾
**来源维度**:F03-components-A

### F-071 [MEDIUM|CONFIRMED] `frontend/src/components/pipeline/DagEdge.tsx:31`
**标题**:计算中节点状态点/边流动动画无数据源，永不触发
**证据链(claim)**:DagEdge.tsx:31 `const computing = (props.data?.computing as boolean | undefined) ?? false;` —— 全仓库 grep 无任何代码写入 edge.data.computing（connectNodes 在 usePipelineStore.ts:383-405 创建边时不含该字段）；节点 `state.status` 仅初始加载时来自后端，execute/preview_updated 只更新 pipelineState（usePipelineStore.ts:466-475,515-526）从不更新节点/边状态。规格 dag-editor-design §3.4「计算中 stroke-dasharray: 6 3 + dash 动画 0.8s」、§7 状态矩阵「计算中节点状态点脉冲动画 + 边虚线流动 / 计算完成所有节点绿点」未实现。
**失败场景**:管线执行/参数变更触发计算时，所有节点状态点恒为灰色 idle、所有边恒为静态实线，用户得不到任何执行进度反馈
**来源维度**:F31-frontend-docs-gap

### F-072 [MEDIUM|CONFIRMED] `frontend/src/components/preview/PreviewView.tsx:186`
**标题**:Before/After 对比的 Original 原图 URL 无路由，Before 面板恒加载失败
**证据链(claim)**:第 186 行 `const originalImageUrl = activeFileId ? \`/api/files/${activeFileId}/original\` : null;` 使用相对路径，但：vite.config.ts 无任何 proxy 配置；仓库中唯一的 convertFileSrc 使用点仅针对后端事件下发的绝对路径（第 191-193 行）；后端（crates/imgcore-tui）不存在 original 相关的命令或 HTTP 服务（grep crates 无 'original' 命中）。preview-canvas-design.md §3.3 规定 Original/After 按钮对比模式。
**失败场景**:Develop 模式选中图像后点击 Before/After 切换 → beforePane 的 backgroundImage 指向 /api/files/{id}/original，在 Tauri 自定义协议或 Vite dev server 下均 404 → 'Before' 面板显示空白，Original 对比功能不可用。
**来源维度**:F07-ux-docs

### F-073 [MEDIUM|CONFIRMED] `frontend/src/components/settings/SettingsDialog.tsx:207`
**标题**:设置项保存后从未被消费：主题/网格/吸附全部无效
**证据链(claim)**:settings-dialog-design.md §4 规定 Theme (Dark/Light/System)、Show grid、Snap to grid、Grid size 等设置项；实现中这些值仅写入 useSettingsStore（api/settings.ts:34-67 存取），但 grep 全仓：showGrid/snapToGrid/gridSize 除 SettingsDialog 与 api/settings 外无任何读取方；PipelineEditor 硬编码 `<Background color="rgba(255,255,255,0.015)" gap={32} />`（PipelineEditor.tsx:263）且 ReactFlow 未传 snapToGrid；主题方面 main.tsx:13 硬编码 `<FluentProvider theme={webDarkTheme}>`，hooks/useTheme.ts 的 effectiveTheme 无任何组件调用（grep 无 import）。
**失败场景**:用户在设置中把 Theme 改为 Light、关闭 Show grid、调整 Grid size 并 Save → 界面依旧深色、网格间距依旧 32px、节点拖拽依旧不吸附，设置对运行中的应用无任何可观察效果。
**来源维度**:F07-ux-docs

### F-074 [MEDIUM|CONFIRMED] `frontend/src/stores/useFilmstripStore.ts:96`
**标题**:ContextBar 分组过滤按钮写入无人消费的 filterMode/filterGroupId
**证据链(claim)**:ContextBar.tsx:105-108 分组按钮 onClick 只调 `setFilterMode('group'); setFilterGroupId(g.id);`;而真正渲染列表的 ImageList.tsx:77-83 仅按 V2 字段过滤 `if (activeGroupId) { const group = groups.find((g) => g.id === activeGroupId); ... }`,且依赖数组 [files, sortBy, sortOrder, filterText, filterType, activeGroupId, groups] 不含 filterMode/filterGroupId——这两个字段全仓库只有 ContextBar 自身读写;另外 ContextBar.tsx:54 读 `useAppStore((s) => s.groups)`,而分组 CRUD(createGroup 等)只更新 useFilmstripStore.groups。
**失败场景**:用户在 ContextBar 点分组按钮 → 按钮高亮(primary)但下方胶片列表完全不变(过滤器未接线);新建分组后 ContextBar 的组列表仍显示旧集合(useAppStore.groups 仅 loadFiles 刷新),直到整页重载才出现
**来源维度**:F02-stores

### F-075 [MEDIUM|CONFIRMED] `frontend/src/stores/useOverrideStore.ts:101`
**标题**:四级覆盖系统(All/Template/Group/Image)为死代码，UI 仅剩二进制 Override 开关
**证据链(claim)**:V2 API `setLevel/setOverrideV2/clearOverrideV2/getEffectiveValueV2/hasOverrideV2/getOverrideStatus`（useOverrideStore.ts:27-32 声明、101-144 实现）经全仓库 grep 在组件中零调用点；ContextBar.tsx:73-82 只渲染一个 `checked={overrideEnabled}` 的 ToggleButton「Override」。规格 parameter-panel-design §3.3 ContextBar「4 级覆盖层级切换 All/Template/Group/Image + 各层级覆盖计数」、override.md 全文（继承链、Alt+1..4 切换、覆盖菜单、表达式编辑器 f(x)）均未实现。
**失败场景**:用户按 Alt+1/2/3/4 无反应；面板顶部看不到 4 级 Tab；右键/点击 OverrideDot 无覆盖菜单，表达式编辑入口不存在，只能整体开关 Override
**来源维度**:F31-frontend-docs-gap

### F-076 [MEDIUM|CONFIRMED] `frontend/src/stores/useOverrideStore.ts:103`
**标题**:V2 覆盖层级子系统(setOverrideV2/activeLevel/overrides)零消费者
**证据链(claim)**:接口声明了完整 V2 API:`setOverrideV2/clearOverrideV2/getEffectiveValueV2/hasOverrideV2/getOverrideStatus/setLevel` + `overrides: Record<OverrideLevel, ...>`,但全仓库 grep 无任何组件调用(仅 stores.test 触及 V1 接口);ParameterPanel.tsx:63-66 与 ControlPanel.tsx:47-50 实际消费的均为 V1(images/setOverride/getEffectiveValue/enabled)。clearAllOverrides 里还额外维护 `s.overrides = { all: {}, template: {}, group: {}, image: {} }`。
**失败场景**:约 46 行的 V2 层级覆盖系统(含优先级解析逻辑 getEffectiveValueV2 按 image>group>template>all 遍历)是纯死代码——声明的类型契约对调用方是误导性 API 面;若未来接管覆盖逻辑的开发者误信 V2 接口已接线而调用,将得到静默无效果的行为(写入无人读取的 overrides 映射)
**来源维度**:F02-stores

### F-077 [MEDIUM|CONFIRMED] `frontend/src/stores/usePluginStore.ts:93`
**标题**:isLoading 恒 false:loadPlugins 不设 loading,setIsLoading 零调用者
**证据链(claim)**:loadPlugins 只 `set((s) => ({ plugins, filteredPlugins: applyFilter(...) }))`,成功/失败分支都不触碰 isLoading;setIsLoading 全仓库无调用者(唯一实现于 store 内)。而 PluginBrowser.tsx:42-47 渲染 `{isLoading ? (<Spinner/>) : plugins.length === 0 ? 'No plugins found' : ...}`。失败路径仅有 `console.warn('Failed to load plugins:', e)`——无 toast、无重试。
**失败场景**:启动时后端插件接口慢或失败 → 插件浏览器直接显示误导性的 'No plugins found'(而非加载中/错误态),加载期间也无任何指示;用户无法得知插件列表是空还是加载失败,只能整页重开
**来源维度**:F02-stores

### F-078 [LOW|CONFIRMED] `benches/builtin_ops_bench.rs:103`
**标题**:tone_curve 基准声明非平凡曲线但从未使用,注释与实现不符
**证据链(claim)**:`let _curve: [f32; 7] = [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0];` 注释称 "Slightly non-trivial curve to avoid identity shortcut",但 `_curve` 从未被使用;`ToneCurve::new` 默认参数为 `{"curve_r":[0.0,1.0],...}`(crates/imgcore-ops-builtin/src/ops/tone_curve.rs:63-67),即 2 点恒等 LUT
**失败场景**:当前测量的是恒等映射 LUT 路径;若未来实现注释所防备的 identity 短路优化,该基准将静默测量快路径,数值与真实曲线处理彻底脱节,而代码现状(死变量+误导注释)已为这一陷阱埋雷
**来源维度**:F28-fe-tests-fuzz-bench

### F-079 [LOW|PLAUSIBLE] `crates/imgcore-tui/Cargo.toml:35`
**标题**:未使用的 Rust 依赖:imgcore-schema、parking_lot、imgcore-io 的 reqwest
**证据链(claim)**:imgcore-tui/Cargo.toml:35 `imgcore-schema = { path = "../imgcore-schema" }` 在 src/ 下 0 引用(grep imgcore_schema 全空);imgcore-tasks/Cargo.toml:22 `parking_lot = "0.12"` 在该 crate 0 引用;imgcore-io/Cargo.toml:34 `reqwest = { version = "0.12", optional = true }` 未挂任何 feature(default 列表只有 std/raw/jxl/avif/heif/meta,第 8 行)且 src 0 引用;根 Cargo.toml dev-dependencies(59-69 行)的 serde_json/tokio/insta/proptest 亦无 benches 引用。
**失败场景**:无功能影响,但这些依赖每次 workspace 构建/clippy 均被编译与检查,拖慢构建;reqwest 若未来被误加 feature 开启会静默引入网络依赖
**来源维度**:F30-deps-config

### F-080 [LOW|CONFIRMED] `crates/imgcore-tui/tests/batch_commands_test.rs:25`
**标题**:batch 单测测试自身重实现，从不调用生产函数 cap_history
**证据链(claim)**:history_caps_at_10 没有调用 `cap_history`（生产实现于 imgcore-state/src/batch.rs:59 `while history.len() > 10 { history.remove(0); }`），而是内联复制了同样逻辑：`if history.len() > 10 { history.remove(0); }` 后 `assert_eq!(history.len(), 10)`。retry_limits_per_file 断言字面量 `item.retries >= 3`，retry_selects_failed_items 内联重写 `.filter(|i| i.status == "failed")`。
**失败场景**:生产 cap_history 被改成上限 5、或 batch_retry 的 retry 判定/失败项选择逻辑出现回归，这 3 个测试依旧全绿——测试断言的是测试代码自己，而非生产行为。
**来源维度**:F27-rust-tests

### F-081 [LOW|CONFIRMED] `frontend/package.json:24`
**标题**:三个 npm 依赖声明后从未被引用(@dnd-kit/utilities、plugin-dialog、plugin-fs)
**证据链(claim)**:dependencies 中 `"@dnd-kit/utilities": "^3.2.2"`(第 24 行)、`"@tauri-apps/plugin-dialog": "^2.0.0"`(第 28 行)、`"@tauri-apps/plugin-fs": "^2.0.0"`(第 29 行)在 frontend/src 与 e2e 下均无任何 import(grep 全仓仅命中 package.json 自身);文件对话框走后端命令 files_open_dialog(src/api/files.ts:38),且后端仅注册 tauri-plugin-dialog(imgcore-tui/Cargo.toml:18),tauri-plugin-fs 连 Rust 侧插件都没有注册——纯前端死依赖。
**失败场景**:无直接运行失败,但每次 npm ci 安装无用包体;plugin-fs/plugin-dialog 的 JS 侧若被误用会产生与后端不匹配的 invoke 错误
**来源维度**:F30-deps-config

### F-082 [LOW|CONFIRMED] `frontend/src/__tests__/stores.test.tsx:678`
**标题**:GroupChips 测试渲染硬编码 div 自证自答,组件从未被测
**证据链(claim)**:describe('GroupChips') 的两个用例直接 render 字面量 `<button data-testid="group-chip-g1">Favorites</button>` 与 `<button data-testid="group-add">+</button>`,再断言这些 testid 存在;grep 证实 stores.test.tsx 全文件除第 668 行标题外无任何 GroupChips 引用——真实组件 frontend/src/components/filmstrip/GroupChips.tsx 从未被导入或渲染
**失败场景**:GroupChips 的组列表渲染、空态添加按钮逻辑整体损坏(例如按 store groups 渲染为空),这两个"测试"依旧通过,产生虚假覆盖率
**来源维度**:F28-fe-tests-fuzz-bench

### F-083 [LOW|CONFIRMED] `frontend/src/components/info/RatingEditor.tsx:47`
**标题**:评分错误被吞 + 颜色标签点击无 UI 反馈(状态永久分歧)
**证据链(claim)**:`try { await filesApi.setRating(fileId, r); } catch { /* ignore */ }` 空 catch 吞错;颜色标签 onClick 只调 `filesApi.setRating(...)`(70 行)不更新本地状态,而 `colorLabel` 是静态 prop(InfoPanel 不重取 metadata)→ 点击后激活边框(styles.colorBtnActive)永不出现。
**失败场景**:①点击蓝色标签 → 后端已写入 color_label,但 UI 上所有色点均无高亮边框,刷新/重选文件才可见;②setRating 失败(后端错误)→ 前端星标已本地置位,与后端真实值永久不一致且无任何错误提示。
**来源维度**:F04-components-B

### F-084 [LOW|CONFIRMED] `frontend/src/components/preview/PreviewView.tsx:143`
**标题**:_containerSize 恒不读取：每次容器尺寸变化 setState 引发无效重渲染
**证据链(claim)**:`const [_containerSize, setContainerSize] = useState({ w: 0, h: 0 })`（line 143）在 ResizeObserver 回调中 `setContainerSize({w, h})`（line 150），但 `_containerSize` 全组件从未被读取——纯死状态，每次窗口拖拽尺寸变化都强制重渲染整个预览（含大图 img 与 useMemo 链）。
**失败场景**:窗口拖拽缩放时 ResizeObserver 逐帧触发 → setState → 整个 PreviewView 及其子组件连续重渲染，仅产生无意义的渲染开销（死代码副作用）。
**来源维度**:F01-react-hooks

### F-085 [LOW|CONFIRMED] `frontend/src/components/widgets/ColorWidget.tsx:37`
**标题**:ColorWidget/FilePathWidget 不可达死代码(后端从不产出对应 widget)
**证据链(claim)**:后端 widget 推断(imgcore-tui/src/commands/operators/mod_utils.rs:92-107)分支仅有 Bool/Enum/Curve/Slider/Number/Text,永不产出 'Color'/'Path';前端 widgetKindToParamType(usePluginStore.ts:157-172)把 'path' 映射为 'string'(TextWidget),'color' 分支同样无输入来源 → ColorWidget、FilePathWidget 永不被渲染,是纯死代码。
**失败场景**:任何算子的颜色/路径参数都会渲染为 TextWidget 自由文本输入:用户在颜色框输入 '#ff0000' 之外的任意字符串(如 'red'、空串)都会被原样提交到算子参数,无任何校验(且该缺陷因死代码路径而无法通过 UI 观察修复效果)。
**来源维度**:F04-components-B

### F-086 [LOW|CONFIRMED] `frontend/src/hooks/useTauriCommand.ts:30`
**标题**:hooks 基础设施层全部死代码,且 useTauriCommand 失败被吞为 null 返回
**证据链(claim)**:useTauriCommand/runCommand、useAppEvents(useTauriEvent.ts:8)、usePing 在 frontend/src 中零引用(已 grep 验证;App.tsx:57-99 内联实现事件接线与 5s ping,main.tsx 也不经 useAppEvents);同时 useTauriCommand.ts:26-30 catch 分支 `setError(msg); onError?.(msg); return null` 把错误吞成 null,失败时 data 保留上一次成功值不清空。
**失败场景**:若任何调用方 `const res = await execute()` 后仅判 `if (res)`:命令失败时拿到 null,无法区分"无数据"与"失败",旧 data 继续渲染在 UI 上;该层未被接线意味着其缺陷完全不可见,且与 App.tsx 内联实现出现双份行为漂移。
**来源维度**:F08-utils-infra

### F-087 [LOW|CONFIRMED] `frontend/src/hooks/useTauriEvent.ts:8`
**标题**:6 个自定义 hooks 全部零调用点：useAppEvents/usePing/useResize/useTauriCommand/useTheme/useContextMenu 为死代码
**证据链(claim)**:grep 全 src 仅 `App.tsx:16 import { useKeyboard }` 一处引用 hooks/ 下的 hook；useAppEvents 注释明示 'Should be called once at the App level'，但 App.tsx 实际在 useEffect 里内联了 setupEventListeners（line 89）+ teardown（line 97）重复实现，其余 5 个 hook 无任何 import 点——整套 hook 模块（含各自监听/interval/竞态逻辑）从未执行。
**失败场景**:维护者按 hooks/ 目录导出名推断功能已接线（例如认为主题跟随系统、后端 ping 由 usePing 轮询），实际全部未生效；同时 6 个 hook 的错误路径（如 useResize 拖拽中卸载泄漏 window 监听）无测试覆盖地留存。
**来源维度**:F01-react-hooks

### F-088 [LOW|CONFIRMED] `frontend/src/main.tsx:13`
**标题**:主题设置是死控件：FluentProvider 硬编码 webDarkTheme，useTheme 零调用
**证据链(claim)**:main.tsx 恒渲染 `<FluentProvider theme={webDarkTheme}>`（line 13）；SettingsDialog 暴露 dark/light/system 的 themeMode 选择（SettingsDialog.tsx:132-141）并持久化到后端，但唯一消费方 `useTheme()`（hooks/useTheme.ts，含 prefers-color-scheme 分支）在 src 下无任何 import 点——设置被验证、保存、但从未被应用。
**失败场景**:用户在设置里选 Light 或 System 并保存 → 应用界面始终为深色，不跟随系统偏好；该设置项是纯摆设（UI 承诺的功能未实现）。
**来源维度**:F01-react-hooks

### F-089 [LOW|CONFIRMED] `frontend/src/routes/DevelopView.tsx:45`
**标题**:DAG/Preview 中央垂直分割条拖拽无效（onResize 为空函数）
**证据链(claim)**:layout-design.md §5.3 规定中央面板默认 50%/50% 且'通过 4px 手柄拖拽调整'；实现为 `<Splitter direction="vertical" onResize={() => {}} />`（第 45 行）。Splitter.tsx:71-75 在拖拽时仅调用 `onResize(current - startPos.current)`，空函数直接丢弃 delta；PipelineEditor 与 PreviewView 的尺寸完全由 flex 布局决定，无任何状态接收该回调。
**失败场景**:用户在 DAG 编辑器与预览画布之间按住 4px 分割条上下拖动 → 鼠标移动触发 onResize(±N)，但没有任何尺寸变化，拖拽结束分割比例与开始完全一致。
**来源维度**:F07-ux-docs

### F-090 [LOW|CONFIRMED] `frontend/src/stores/usePipelineStore.ts:296`
**标题**:预设应用链路未接线：loadPipeline 只改本地不推后端，且无 UI 调用
**证据链(claim)**:loadPipeline（usePipelineStore.ts:296-306）只 set 本地 nodes/edges/pipelineId，全程不调用 pipelineApi.setGraph，后端 active_pipeline 仍是旧图；且全前端 grep 无任何组件调用 loadPipeline/presetsApi——预设保存/加载 API 表面（presets_save/presets_get/pipeline_load）没有任何 UI 接线。
**失败场景**:即使预设加载被接入 UI：用户点击"加载预设"后立即触发预览/批处理 → preview_request/pipeline_execute 渲染的是后端 active_pipeline 中的旧管线图（presets 命令从未把预设写回 active_pipeline），前端画布显示新图、输出却是旧图，预设应用后管线实际未改变。
**来源维度**:F15-preview-ops-rest

### F-091 [LOW|CONFIRMED] `fuzz/fuzz_targets/abi_parser.rs:6`
**标题**:abi_parser fuzz target 不调用任何项目代码,为纯桩靶
**证据链(claim)**:fuzz_target! 内仅 `if let Ok(value) = serde_json::from_slice::<serde_json::Value>(data) { if let Some(arr) = value.get("function_names").and_then(|v| v.as_array()) { let _ = arr.len(); } }`——只对泛型 JSON Value 取 `.len()`,从未调用 imgcore-plugin 任何函数;全仓库 grep 证实 `function_names` 字段在 crates/imgcore-plugin(真正描述符解析是 manifest.rs 的 PluginManifest::from_json)中零命中,注释声称的 "interpret as plugin descriptor" 不成立
**失败场景**:imgcore-plugin 描述符/清单解析存在任意 panic 或内存错误,abi_parser 永远发现不了——它只 fuzz serde_json 的通用 Value 解析(上游已测);fuzz.yml 每日 cron 用 100000 runs 跑该靶,CI 始终"通过",掩盖该攻击面完全未 fuzz 的事实
**来源维度**:F28-fe-tests-fuzz-bench

## 附录组 P3 Stub 遗留与参数假实现 — 43 条

### F-092 [HIGH|CONFIRMED] `crates/imgcore-io/src/readers/avif.rs:46`
**标题**:AVIF reader/writer 与 HEIF writer 全部为恒失败 stub
**证据链(claim)**:AvifReader::read 注册进 CodecRegistry（registry.rs:153）且 FormatDetector 会识别 .avif 魔数，但 read() 无条件返回错误：`Err(IoError::Decode { format: "avif", reason: "AVIF decoder not available; use HEIF reader for AVIF files".into() })`（avif.rs:46-49，注释自认"当前为存根状态"）。AvifWriter（writers/avif.rs:35）与 HeifWriter（writers/heif.rs:35）同样无条件返回 Encode 错误。文档宣称支持 AVIF/HEIF 读写，但任一 .avif 文件必然解码失败、任一 .avif/.heic 导出必然失败——avif feature 依赖的 ravif 依赖完全未被使用。
**失败场景**:用户导入任意合法 AVIF 文件 → FormatDetector 返回 "avif" → 路由到 AvifReader → 恒返回 Decode 错误，即使 libheif-rs 完全能解码 AVIF（HeifReader 注释自称支持 avif 但 can_read 只收 heic/heif）；导出 .heic/.avif 亦恒失败。
**来源维度**:F21-io-meta-thumb-color

### F-093 [HIGH|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/output.rs:73`
**标题**:FileOutput::process 恒返回 NotImplemented，含输出节点的管线整图执行失败
**证据链(claim)**:process 直接返回 `Err(OpError::NotImplemented)`（output.rs:68-74），而 build_graph_from_persisted 仅对 image.input 特殊处理（execution.rs:80-88），image.output 作为普通节点入图执行；前端算子目录（crates/imgcore-tui/src/commands/operators/operators_data.rs:49）明确列出 image.output 算子
**失败场景**:用户通过 pipeline_add_node（接受任意 op_id）添加启用状态的 image.output 节点（或从旧管线文件加载含输出节点的图）→ execute_layer_parallel 执行该节点时返回 NotImplemented → `results?`（parallel.rs:65）传播错误 → 预览/批处理整图失败，报 "execute failed: process not implemented"，保存/导出核心功能完全不可用
**来源维度**:F20-dag-schema

### F-094 [HIGH|CONFIRMED] `crates/imgcore-tasks/src/batch.rs:169`
**标题**:批处理并发/重试/on_error 参数全部死参数，par_iter 无并发上限
**证据链(claim)**:batch_start 接受的 concurrency/retry_count/retry_delay_sec/on_error 只在 commands/batch.rs:46-49 组装进 BatchProcessParams 并存入历史，从未传给调度器：schedule_batch 调用 `handle.batch_scheduler.run(batch_id, preset_arc, paths)`（commands/batch.rs:163-166），而 run 签名 `pub async fn run(&self, batch_id: Uuid, preset: Arc<Preset>, file_paths: Vec<(Uuid, PathBuf, PathBuf)>)` 无 params；执行体直接 `file_paths.par_iter().map(|...| { ... handle.block_on(task.run(&preset)) })`（batch.rs:167-214），rayon 默认按 CPU 核数全核并行，每个文件任务内部 registry.read 解码整幅 f32 图像（50MP RGBA f32 ≈ 800MB）再叠加全图算子拷贝。
**失败场景**:16 核机器批处理 50 张 50MP 照片：16 个文件并发解码，峰值内存 ≈ 16×(解码 f32 800MB + 图执行中间量) ≈ 数十 GB → 进程 OOM 崩溃；用户把 concurrency 设为 1 完全无效（参数被验证但从未使用）
**来源维度**:F24-perf-mem

### F-095 [HIGH|CONFIRMED] `crates/imgcore-tui/src/commands/batch.rs:165`
**标题**:concurrency/retry_count/retry_delay_sec/on_error 四个参数全部未生效
**证据链(claim)**:params_from_input 解析并持久化了全部四项参数，但 schedule_batch 调用 `handle.batch_scheduler.run(batch_id, preset_arc, paths)`（batch.rs:163-165）根本不传 params；scheduler 内 `file_paths.par_iter()`（imgcore-tasks/src/batch.rs:169）走 rayon 全局池，concurrency 完全无效；重试上限在 batch.rs:498 硬编码 `if retries >= 3`，与 params.retry_count 无关（前端 BatchControls.tsx:128 甚至允许用户配置到 10）；retry_delay_sec、on_error 在全仓库无任何读取点（仅 batch.rs/state.rs 出现）。
**失败场景**:用户设置 concurrency=1 期望串行处理，实际仍按 CPU 核数并行；设置 retry_count=10 后仍在第 3 次重试被 batch_retry_limit 拒绝；retry_delay_sec=60 重试仍立即执行；on_error=pause 在文件失败时不会暂停。
**来源维度**:F13-batch-rs

### F-096 [HIGH|CONFIRMED] `frontend/src/api/client.ts:18`
**标题**:错误解析针对 Tauri v1 字符串格式,v2 结构化错误恒显示 [object Object]
**证据链(claim)**:client.ts:16-23 通过 String(err).indexOf('{') + JSON.parse 从拒绝字符串中提取 code/message;但本项目用 @tauri-apps/api ^2.0.0 + tauri 2.11.5,后端 ApiError(Serialize)经 tauri ipc/mod.rs:240-244 `impl<T: Serialize> From<T> for InvokeError`(serde_json::to_value)序列化为 JSON 对象作为 reject 值,`String(err)`="[object Object]" 不含 '{',解析分支永远跳过;api.test.ts:24-25 mock 的 'Error invoking RPC: files_list: {"code":...}' 是 v1 格式,测试通过而生产失败。
**失败场景**:任何后端命令返回 Err(ApiError) 时(如 files_list 的 {"code":"state_error","message":"failed to load state"}):toast 显示 "[object Object]",useLogStore 记录 code='unknown_error',后端提供的错误码与消息全部丢失,依赖日志 code 的诊断/测试断言失效。
**来源维度**:F08-utils-infra

### F-097 [HIGH|CONFIRMED] `scripts/package.sh:15`
**标题**:frontendDist 缺失时 tauri-backend 构建编译期 panic,clean 检出必然失败
**证据链(claim)**:package.sh 第 15 行 `cargo build --release -p imgcore-tui --features tauri-backend` 之前没有任何 `npm run build` 步骤,而 tauri.conf.json:7 的 `"frontendDist": "../../frontend/dist"` 所指目录被 frontend/.gitignore:2 `dist/` 忽略、不随仓库分发。tauri-backend feature 启用了 `tauri?/custom-protocol`(imgcore-tui/Cargo.toml:12),tauri-macros-2.6.3/src/context.rs:155 `dev: cfg!(not(feature = "custom-protocol"))` 使 dev=false,tauri-codegen-2.6.3/src/context.rs:187-190 执行 `if !assets_path.exists() { panic!("The `frontendDist` configuration is set to `{path:?}` but this path doesn't exist") }`。同因影响 Makefile.toml:73(build-release 任务及依赖它的 e2e/e2e-ui/e2e-ci)与 .github/workflows/ci-e2e.yml 的 "Build app" 步骤(该 workflow 只有 `npm ci`,无 vite build),只有 dev.sh 先跑了 npm run build。
**失败场景**:干净检出(无 frontend/dist)后运行 `bash scripts/package.sh`、`cargo make e2e` 或 ci-e2e.yml → 编译期 panic 'The `frontendDist` configuration is set to `../../frontend/dist` but this path doesn't exist',release/e2e 管线全部中断
**来源维度**:F30-deps-config

### F-098 [MEDIUM|CONFIRMED] `crates/imgcore-color/src/transform.rs:120`
**标题**:builtin_icc 忽略色彩空间标签,非 sRGB 转换恒为恒等
**证据链(claim)**:`fn builtin_icc(_tag: ColorSpaceTag) -> ColorResult<Vec<u8>>`（transform.rs:120）参数 `_tag` 未使用，所有标签一律返回 `Profile::new_srgb()` 缓存：`let cached = SRGB_ICC.get_or_init(|| Profile::new_srgb().icc()...)`（transform.rs:122-128）。因此 `transform_builtin(img, DisplayP3, Srgb, ...)`（transform.rs:86-95）实际执行 sRGB→sRGB 恒等变换，P3/Rec2020/ProPhoto 用户看到"转换成功"但像素毫无变化。
**失败场景**:用户/算子请求 DisplayP3→sRGB 或 ProPhoto→Rec2020 转换 → 返回成功但输出与输入逐像素相同（sRGB profile 对 sRGB profile），宽色域颜色未经任何转换，下游颜色管理结果错误。
**来源维度**:F21-io-meta-thumb-color

### F-099 [MEDIUM|PLAUSIBLE] `crates/imgcore-io/tests/e2e_category1_decode.rs:51`
**标题**:14 个解码 e2e 测试中 13 个因 fixture 缺失静默跳过
**证据链(claim)**:每个测试都以 `let p = fixture("sample.png"); if !p.exists() { eprintln!("skip: ..."); return; }` 开头，而 workspace 唯一存在的 fixture 只有 `tests/fixtures/sample.jpg`（已 ls 验证）。sample.png/tiff/webp/dng/jxl/heic/avif/cr2/nef/arw/raf/orf/rw2 全部不存在——PNG/TIFF/WebP/DNG/JXL/HEIF/AVIF 及 6 种 RAW 解码器在测试套件全绿的情况下实际零覆盖。e2e_decode.rs 与 e2e_category2_encode.rs 存在同样模式。
**失败场景**:StdImageReader 对 PNG/TIFF/WebP 的解码逻辑完全损坏（例如返回全黑或错误尺寸），`cargo test` 仍全绿：13 个测试各自打印 skip 后直接 return Ok；任何回归都不会被发现。
**来源维度**:F27-rust-tests

### F-100 [MEDIUM|CONFIRMED] `crates/imgcore-io/tests/e2e_encode.rs:26`
**标题**:JXL 编码 roundtrip 测试吞掉编码失败，且 avif 测试为 stub 背书
**证据链(claim)**:`let result = writer.write(...).await; // May fail if jpegxl-rs encoder isn't compiled with vendored feature; if result.is_ok() { assert!(tmp.exists()); ... }`——编码 Err 时测试直接通过；test_avif_encoder_stub 则断言 `assert!(result.is_err()); // avif encoder is a stub`，把'仍是 stub'写成验收标准。
**失败场景**:JpegXlWriter 编码路径全部损坏（如特征未启用/库缺失），e2e_encode 依旧绿；AVIF 写入器永远返回错误这一'预期'行为被测试固定下来，未来实现真实编码时该测试必然先炸。
**来源维度**:F27-rust-tests

### F-101 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/color_space.rs:66`
**标题**:ColorSpace 算子 pass-through:参数被完全忽略
**证据链(claim)**:process() 中 `let output = inputs.first().map(|img| vec![SharedImage::clone(img)])` 直接克隆输入,`params` 的 from/to/intent 从未被读取;注释 'SP1: pass-through — real conversion via lcms2 will be in SP2.' 而 SP2 的 lcms2 真实实现(imgcore-color IccTransform)存在但全库零调用。算子经 OpRegistry(registry.rs:129)注册,真实管线 execution.rs:89 会执行它。
**失败场景**:用户在管线上添加 image.color_space,把 to 设为 display_p3/lab(前端由 color_space_schema 渲染 enum 选择)→执行后输出像素与输入完全相同,无任何错误提示,用户得到错误的'转换后'结果
**来源维度**:F33-lazy-scan

### F-102 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/contrast.rs:78`
**标题**:Contrast 忽略 vibrance 参数，且默认 saturation 与 schema 语义不一致
**证据链(claim)**:process 仅读取 contrast/saturation（78-81 行）并传给 apply_contrast_sat_safe，"vibrance" 从不读取；op 默认参数 `"saturation": 0.0`（29 行），而 schema 默认 saturation=1.0（builtin_schemas.rs:174-177）且算子中性值为 0（因子=1+sat）
**失败场景**:vibrance 滑块无任何效果；按 schema 默认值初始化的前端表单发出 saturation=1.0 → 实际施加 2 倍饱和度，而直接新建算子（默认 0.0）为 1 倍——同一"默认值"在两条路径产生不同图像
**来源维度**:F20-dag-schema

### F-103 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/contrast.rs:79`
**标题**:vibrance 参数被完全忽略
**证据链(claim)**:process 仅读取 contrast 与 saturation(第 78-79 行),`vibrance` 在默认 params(第 30 行)与 schema `contrast_sat_vibrance_schema` 中声明(默认 1.0,范围 [0,2]),但全程无任何读取;算子标题即为 "ContrastSatVibrance",TUI 描述 "Contrast, saturation and vibrance"(operators_data.rs:54)。
**失败场景**:设置 vibrance=2.0 时输出与 vibrance=0 完全相同,振动感滑块为死控件,声明中的功能未实现。
**来源维度**:F19-ops-builtin

### F-104 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/crop_rotate_flip.rs:76`
**标题**:angle 参数被静默忽略(旋转 stub)
**证据链(claim)**:process 只读取 x/y/width/height/flip_h/flip_v(第 76-83 行),`angle` 参数(默认 0.0)在 process 中从未被读取——全文件仅出现在默认 params 中。算子注册显示名 "Crop / Rotate / Flip"(registry.rs:110),schema 声明 angle ∈ [0,360](crop_rotate_flip_schema),但设置任何角度都不会旋转,也不报错。
**失败场景**:用户在 UI 中把 angle 设为 90 保存并执行,输出与原图相同(仅裁剪/翻转生效),旋转功能静默失效,无任何错误提示。
**来源维度**:F19-ops-builtin

### F-105 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/tone_curve.rs:40`
**标题**:单元素 LUT 使全图输出恒为常量(全黑/全白)
**证据链(claim)**:`let hi = if lo + 1 < len_minus_one { lo + 1 } else { len_minus_one };` 当 LUT 长度 1 时 len_minus_one=0,last=0,`idx = v*last = 0`,lo=hi=0,frac=0,`a + (b - a) * frac = lut[0]` —— 每个像素输出都等于 lut[0](如 [0.0] → 全黑);process 中 `filter_map(|v| v.as_f64())` 还会静默丢弃非数字元素(如 [0.0, "x"] → [0.0]),schema 虽声明 minItems 2 但无校验。
**失败场景**:传入 curve_r=[0.0] 或含非法元素被过滤后只剩单元素的曲线(如 [0.0, 1.0, 1.5] 中的 1.5 未被过滤但 ["a", 0.5] 会),R 通道全部变 0 输出黑色图像,无任何错误提示。
**来源维度**:F19-ops-builtin

### F-106 [MEDIUM|CONFIRMED] `crates/imgcore-tasks/src/parallel.rs:43`
**标题**:输入拼接忽略 Edge 端口路由，多输入节点数据错乱/被丢弃
**证据链(claim)**:执行路径把每个前驱的全部缓存输出 `inputs.extend(cached.iter().cloned())` 按 petgraph 边序拼接（parallel.rs:43-49、executor.rs:56-63），Edge.src_port/dst_port（graph.rs:20-28）从不参与路由；connect 也不校验端口（无 IncompatiblePorts 产生路径）；恢复时硬编码 `graph.connect(*s, 0, *d, 0)`（execution.rs:118）
**失败场景**:e2e_c2_diamond_dag 测试中 out 节点以端口 0/1 双输入连接，但算子只取 inputs.first() → 端口 1 的输入被静默丢弃；任何多输入（如合成/混合）或多输出算子接入后数据流必然错乱，且不报错
**来源维度**:F20-dag-schema

### F-107 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:223`
**标题**:files_metadata 恒返回 image_info=None/exif 全 None/gps=None
**证据链(claim)**:files.rs:223-238 硬编码 `image_info: None`、ExifSummary 六个字段全 None、`gps: None`，仅透传库内 rating/tags；size/mtime 来自 add_path_to_library 的伪造值 `size: 0`、`mtime: chrono::Utc::now().timestamp()`（files.rs:23-24，导入时刻而非文件真实日期）。文档 docs/api/commands.md:207-214 承诺返回"完整元数据（EXIF、评分、标签、GPS 等）"。
**失败场景**:InfoPanel 对任何文件都显示无 EXIF/无尺寸/无 GPS——即使照片含完整 EXIF 与 GPS；文件大小恒显示 0，日期恒为导入时刻，信息面板为纯占位输出。
**来源维度**:F14-files-groups

### F-108 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:226`
**标题**:files_metadata 恒返回全 None 的 EXIF/图片信息
**证据链(claim)**:files_metadata 构造 `image_info: None, exif: ExifSummary { camera_make: None, camera_model: None, lens: None, aperture: None, shutter_speed: None, iso: None, date_taken: None }, gps: None`,从不打开文件读取元数据;而 imgcore-io/src/metadata/exif.rs 有真实的 `read_exif()` 实现(基于 exif::Reader)全库零调用;files_add 也只存 size:0/mtime:now。
**失败场景**:导入任何带 EXIF 的 JPEG→InfoPanel 的 ExifView 永远显示空字段;EXIF 读取器成为死代码;前端 HistogramView/ExifView 依赖的元数据链路整体空转
**来源维度**:F33-lazy-scan

### F-109 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:255`
**标题**:files_histogram 恒返回全零直方图（stub），路径校验后被丢弃
**证据链(claim)**:命令先校验文件存在性但把路径立即丢弃：`let _path = { ... state.library.file(file_id) ... .path.clone() };`，随后返回写死的零数据 `r: vec![0u32; 256], g: vec![0u32; 256], ... bins: 256`。参数被验证但从未使用，无任何测试覆盖该命令（imgcore-tui/tests 中 grep 不到 files_histogram）。
**失败场景**:前端调用 files_histogram 查看任一直方图，得到的永远是 256 个全零 bin——曲线为 0 的假数据，且文件存在性错误会被正确报告，制造'文件没问题、直方图全零'的矛盾观感。
**来源维度**:F27-rust-tests

### F-110 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:264`
**标题**:files_histogram 恒返回 256 个 0 的直方图 stub
**证据链(claim)**:files_histogram 不读取任何图像数据,直接返回 `r: vec![0u32; 256], g: vec![0u32; 256], b: vec![0u32; 256], luminance: vec![0u32; 256], bins: 256`(行 264-270),且路径 `let _path = {...}` 获取后即丢弃。前端 HistogramView 将其绘制为画布(HistogramView.tsx:34-46)。
**失败场景**:用户对任何图片打开直方图面板 → 永远显示全零平直线,曝光/通道分布信息完全虚假,与文件内容无关;该命令形同占位,无法辅助任何调色决策
**来源维度**:F06-types

### F-111 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:265`
**标题**:files_histogram 恒返回全零直方图 stub，bins 参数前后端不一致
**证据链(claim)**:后端 `files_histogram(file_id: Uuid, wrapper)` 签名根本没有 bins 参数（前端 files.ts:27-28 却发送 `{ fileId, bins }`），且返回值硬编码为全零：`r: vec![0u32; 256], g: vec![0u32; 256], ... bins: 256`（files.rs:264-270）；file_id 仅用于存在性检查，路径取完即弃：`let _path = { ... state.library.file(file_id)...path.clone() }`（files.rs:255-263）。
**失败场景**:InfoPanel/HistogramView.tsx:34 请求直方图：任何文件、任何内容下都返回 256 个零值 bin，UI 恒渲染平坦零线直方图；bins 参数被静默丢弃，指定 64/128 bin 均返回 256。
**来源维度**:F09-invoke-contract

### F-112 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:361`
**标题**:files_open_dialog 忽略 multiple 参数且阻塞 async 运行时
**证据链(claim)**:前端传 `filesApi.openDialog(true)` 即 `{ multiple }`（frontend/src/api/files.ts:37-38），合并设计规格明确 `files_open_dialog → 扁平: multiple, filters`（docs/superpowers/specs/2026-07-27-backend-v2-merge-design.md:54）；但命令签名 `pub async fn files_open_dialog(app: tauri::AppHandle, wrapper: ...)`（files.rs:347-350）未声明任何参数，multiple 被 serde 静默丢弃、恒走 `blocking_pick_files()` 多选；且 async fn 内阻塞调用占住 async 运行时线程直至用户关闭对话框。
**失败场景**:传 multiple=false 仍弹多选框，单选模式不可用（规格要求的功能缺失）；对话框打开的数分钟内，同一运行时上派发的其他命令（preview_request、files_list 等）排队阻塞。
**来源维度**:F14-files-groups

### F-113 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/preview.rs:28`
**标题**:preview_request 忽略 pipeline_id 参数，恒渲染 active_pipeline
**证据链(claim)**:签名 `pub async fn preview_request(file_id: Uuid, _pipeline_id: Option<Uuid>, app, wrapper)`（preview.rs:26-31）——`_pipeline_id` 下划线前缀声明后函数体从未读取；前端 `await previewApi.request(fileId, pipelineId)`（frontend/src/stores/usePipelineStore.ts:85）按『指定 pipeline 渲染预览』的契约传参，后端却只校验并使用 `state.active_pipeline`（preview.rs:43-52）。
**失败场景**:用户在两个已保存 pipeline 间切换并请求预览：无论传哪个 pipelineId（且 camelCase 键也传不进后端），预览结果恒来自当前 active_pipeline；预览内容与用户选择的 preset 不一致，属明确功能错误。
**来源维度**:F09-invoke-contract

### F-114 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/preview.rs:145`
**标题**:preview_cancel 是假取消:任务继续执行并产出结果
**证据链(claim)**:preview_cancel 仅从 RENDER_STATES 移除条目(第152-153行 states.remove(&render_id)),未触碰任何执行取消路径;render_pipeline_for_file 内 pipeline.rs:57 `let cancel = CancelToken::new();` 新建的 token 是局部变量,从未被任何取消者持有,spawn 的任务(preview.rs:90-123)照常解码/执行/写 PNG,并在完成回调里把 pipeline_state 置 done/error(preview.rs:104-121)且发出 'ok'/'error' 事件。
**失败场景**:用户对慢速预览调用 preview_cancel 后:preview_status 立即返回 render_not_found(条目已删),但数秒后 UI 仍收到 'ok' 的 app_event、pipeline_status 翻转为 done,渲染 PNG 也留在 render_cache——取消无效且产出与取消相矛盾的完成信号。
**来源维度**:F17-concurrency

### F-115 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/system.rs:46`
**标题**:system_info 硬编码 total_mb=0/used_mb=0,状态栏恒显示 "x / 0 GB"
**证据链(claim)**:第 45-49 行 `"memory": { "total_mb": 0, "used_mb": 0, "process_mb": process_mb() }`——total/used 硬编码为 0 且无任何注释;前端 frontend/src/components/layout/StatusBar.tsx:81 直接渲染 `(ram.total_mb / 1024).toFixed(0)} GB`。system_diagnostics:80 的 `"cache_hit_ratio": 0.0` 有注释说明("无统计源,如实保持 0"),而 memory 字段没有。
**失败场景**:UI 状态栏显示 "4.2 / 0 GB",总内存恒为 0.0 GB,用户看到错误的系统内存信息;后续若有人把 used_mb 当真接入 UI,展示亦为恒 0
**来源维度**:F30-deps-config

### F-116 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/main.rs:64`
**标题**:batch_progress 事件 state/stages/elapsed/eta 恒硬编码，无终态事件
**证据链(claim)**:batch 进度桥发射的载荷中 `"state": "running"`、`"stages": []`、`"elapsed_sec": 0`、`"eta_sec": null` 全部为硬编码常量（main.rs:59-75），只有 done/total/success/failed/current_file 来自真实调度器；而 BatchScheduler 仅在每文件完成时 progress.send 一次（imgcore-tasks/src/batch.rs:203-210），完成/暂停/取消/出错均不发任何消息。spec 2026-07-26-backend-api-v2-design.md:1335-1340 规定 batch_progress 触发条件含『每完成一个文件 / 暂停 / 完成 / 出错』且 state ∈ running/paused/completed/cancelled。
**失败场景**:批次完成后最后一个事件仍带 state=running：前端 onBatchProgress（useBatchStore.ts:402）把 s.status.state 置为 running、isRunning 保持 true，批次结束 UI 仍显示运行中直至 5s 轮询；每来一个事件 elapsed_sec 被重置为 0（BatchProgress.tsx:123 的计时器回跳），stages 被清空为 []（BatchView.tsx:76 的阶段条在轮询间隙消失）；暂停态永远不反映，useBatchStore.ts:432-433 的 completed/cancelled 分支成为死代码。
**来源维度**:F10-event-contract

### F-117 [MEDIUM|PLAUSIBLE] `frontend/e2e/watchdog/Watchdog.ts:108`
**标题**:断言助手为 stub:expectNoConsoleErrors 恒 true,data-hash 断言必败
**证据链(claim)**:第 108 行 `expectNoConsoleErrors(): Promise<boolean> { return true; }` 无条件返回 true(注释称'由 ConsoleMonitor 实时检测'但该通道已死);第 97-104 行 expectPreviewUpdated 与第 116-131 行 expectSliderUpdatesPreview 均依赖元素的 `data-hash` 属性,而全 frontend/src(grep 验证)无任何 data-hash,preview-img 组件(src/components/preview/PreviewImage.tsx:86-92)没有该属性——expectPreviewUpdated 恒返回 false;expectSliderUpdatesPreview 的 waitForFunction 条件 `el.getAttribute('data-hash') !== hash` 恒假,3s 后必然 `terminate({type:'🛑 DEGRADATION'})`。
**失败场景**:任一 spec 经 helpers/degradation.ts:17-25 调用 expectPreviewResponds → 3 秒后无端触发 🛑 DEGRADATION → afterEach 全局断言失败,即使预览实际正常更新;而调用 expectNoConsoleErrors() 无论控制台有无错误都返回 true,断言完全无效。
**来源维度**:F26-e2e-infra

### F-118 [MEDIUM|CONFIRMED] `frontend/src/App.tsx:127`
**标题**:Ctrl+B 折叠 Filmstrip 是 stub（注释 'will be wired later'）
**证据链(claim)**:第 127 行 `{ key: 'b', ctrl: true, handler: () => { /* toggle filmstrip — will be wired later */ }, description: 'Toggle Filmstrip' }` 为空实现。layout-design.md §8.2/§9.1 与 layout.md '键盘导航' 均明确规定 `Ctrl+B 折叠/展开 Filmstrip`。
**失败场景**:任意模式下按下 Ctrl+B → 快捷键匹配并 preventDefault，但 handler 空转，Filmstrip 面板不折叠、无任何 UI 反馈。
**来源维度**:F07-ux-docs

### F-119 [MEDIUM|CONFIRMED] `frontend/src/components/batch/BatchControls.tsx:180`
**标题**:Apply to All 仅写日志不执行任何应用；Preset/Override 下拉硬编码无 onChange
**证据链(claim)**:第 180-188 行 onClick 仅执行 `state.addLog({ level: 'info', code: 'settings_applied', message: \`Settings applied to ${count} queued items\` })`——不调用任何参数下发 API，未改变队列项；同时第 155-159 行 Preset Select `value="default"` 硬编码单选项，第 164-174 行 Override Select `value="none"` 且无 onChange，均为无状态死控件。batch-components-design.md §3.4 规定 Apply to All 按钮与 Preset (Default/High Quality/Web Export) 枚举。
**失败场景**:用户修改 Concurrency/Retry 后点击 'Apply to All' → 仅日志区新增一条 'Settings applied to N queued items'，队列文件的处理参数并未被应用（日志内容与事实不符）；Preset/Override 下拉无法选择任何选项。
**来源维度**:F07-ux-docs

### F-120 [MEDIUM|CONFIRMED] `frontend/src/components/batch/BatchProgress.tsx:111`
**标题**:Processing 统计恒为 0(与 batch_status 计数语义不匹配)
**证据链(claim)**:`const processing = done - success - failed;` — 后端两种模式均满足 done==success+failed:live 模式(imgcore-tasks/src/batch.rs counters c.1/c.2 每次结果必增其一,`c.0 += 1` 同锁推进)与派生模式(commands/batch.rs `done = base_success + base_failed`)。故该表达式恒等于 0;正在处理的文件反而被计入 `pending = total - done`。
**失败场景**:批处理运行中(处理到第 3/10 个文件):UI 显示 Processing 0、Pending 8,同时 'Processing' 统计永远不可能显示非零值,用户无法得知当前有几个文件在处理。
**来源维度**:F04-components-B

### F-121 [MEDIUM|CONFIRMED] `frontend/src/components/filmstrip/ImageList.tsx:141`
**标题**:30 秒重试轮询把整个库的缺失缩略图一次性重拉，RAW 等格式永不成功形成无限风暴
**证据链(claim)**:定时器每 30s 执行 `const ids = sortedFiles.map(f => f.id); const missingIds = ids.filter(id => !state.thumbnailEntries.has(id)); state.loadThumbnails(missingIds, 'small')`（ImageList.tsx:137-148），不区分可见区；而 thumb 解码只用 image crate（jpeg/png/tiff/webp，imgcore-thumb/Cargo.toml:15），对 dng/cr2/nef/arw/raf/avif/heif/jxl（文件对话框明示支持，files.rs:356-359）一律 ThumbError::Decode 失败，这些文件永远留在 missingIds。
**失败场景**:5000 张含 RAW 的图库：每次 30s tick 把全部未成功 id 打包进一个 files_thumbnails 命令（首次 tick 甚至包含整个库），后端顺序重试全尺寸解码，RAW 项永远失败 → 无限重试风暴 + IPC 负载线性膨胀，且与滚动触发叠加并发
**来源维度**:F24-perf-mem

### F-122 [MEDIUM|CONFIRMED] `frontend/src/components/layout/StatusBar.tsx:116`
**标题**:状态栏右段硬编码 sRGB/32-bit，缩放比与 Batch 队列数缺失
**证据链(claim)**:StatusBar.tsx:116,118 渲染常量 `<span>sRGB</span>` `<span>32-bit</span>`，不来自 systemInfo 也不随图像变化；Develop 模式规格要求的缩放比（statusbar-design §4.4「66%」）未渲染；Batch 模式要求的队列数（§4.2「6 files in queue」）未实现，左段恒为 line 93 `{files.length} images`（library 文件数）。
**失败场景**:打开任意图像（无论色彩空间/位深）状态栏恒显示 sRGB 32-bit；Batch 处理中左段仍显示图库文件数而非队列数；缩放预览后右段不显示缩放比
**来源维度**:F31-frontend-docs-gap

### F-123 [MEDIUM|CONFIRMED] `frontend/src/components/preview/PreviewView.tsx:244`
**标题**:预览画布核心交互缺失：无滚轮缩放/中键平移/全屏/←→切图
**证据链(claim)**:canvas div（PreviewView.tsx:244）无任何 onWheel/onMouseDown 平移处理；PreviewImage.tsx:83 仅 `transform: scale(${zoom}), transformOrigin: 'top left'` 且无 pan 状态；工具栏无 ⛶ 全屏按钮；App.tsx 快捷键表无 ←/→。规格 preview-canvas-design §3.2「中键拖拽平移 / 滚轮缩放」、§5「滚轮以光标为中心缩放 / 中键拖拽平移 / 点击 ⛶ 全屏预览（Esc 退出）/ 快捷键 ← → 切换图像」全部未实现。
**失败场景**:用户滚轮缩放无任何响应；点击放大到 200% 后图像以左上角为原点溢出画布，无法平移查看边缘内容；对比模式下 Before 窗格也不应用缩放
**来源维度**:F31-frontend-docs-gap

### F-124 [LOW|CONFIRMED] `crates/imgcore-color/src/transform.rs:145`
**标题**:IccTransform 唯一测试用全零图像断言恒等，且 builtin_icc 忽略 tag
**证据链(claim)**:test_icctransform_builtin_identity 的输入是 `ImageF32::new(4, 4, 4, ...)`（全零像素），对全零图断言 `(p[c] - sp[c]).abs() < 0.01` 恒成立——任何'输出恒为零'的损坏实现都能通过；同时 `builtin_icc(_tag: ColorSpaceTag)` 忽略 tag 参数，所有 ColorSpaceTag 都回退到 sRGB profile，非 srgb 的 from/to 请求被静默当作 sRGB→sRGB。
**失败场景**:transform_builtin(Srgb→LinearRgb) 被静默执行成 sRGB→sRGB 或输出全零，唯一测试仍全绿——tag 分派错误与像素路径损坏均无检测手段。
**来源维度**:F27-rust-tests

### F-125 [LOW|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/metadata.rs:62`
**标题**:MetadataNode 算子 pass-through:tag/value 被忽略
**证据链(claim)**:process() 中 `let output = inputs.first().map(|img| vec![SharedImage::clone(img)])` 直接克隆;set_params 接受任意 tag/value(注释 'metadata editing will be implemented in SP2'),但 process 从不读取 params,元数据编辑功能整体未实现且不报错。
**失败场景**:用户设置 tag=Copyright value=某串并执行→输出文件的元数据未发生任何变化,无错误提示
**来源维度**:F33-lazy-scan

### F-126 [LOW|PLAUSIBLE] `crates/imgcore-tui/src/commands/batch.rs:218`
**标题**:batch_cancel/pause/resume 忽略 batch_id，按批次控制不生效
**证据链(claim)**:`pub async fn batch_cancel(batch_id: Option<Uuid>, ...) { let _ = batch_id; wrapper.0.batch_scheduler.cancel(); Ok(()) }`（batch.rs:213-221，batch_pause/batch_resume 同 pattern 于 224-241）——batch_id 被显式丢弃（`let _ =`），命令恒作用于『当前调度器』，与前端契约 `cancel: (batchId?: string) => api.invoke<void>('batch_cancel', { batchId })`（frontend/src/api/batch.ts:11）宣称的按批次语义不符。
**失败场景**:前端对历史批次调用 `batchApi.cancel(旧批次id)` 想取消指定批次：后端忽略该 id，直接取消当前正在运行的调度批次（可能是另一个任务）；暂停/恢复同理作用于全局而非指定批次，多批次管理下操作目标错误。
**来源维度**:F09-invoke-contract

### F-127 [LOW|CONFIRMED] `crates/imgcore-tui/src/commands/batch.rs:451`
**标题**:eta_sec 恒硬编码 None，elapsed_sec 在批结束后丢失
**证据链(claim)**:BatchFullStatus 构造中 `eta_sec: None`（batch.rs:451）为硬编码，全代码无任何 ETA 计算；`elapsed_sec: if running { Some((now_ms() - record.started_at).max(0) as u64 / 1000) } else { None }`（batch.rs:446-450）——批完成后 elapsed 变为 None，已记录的 started_at 明明仍在；main.rs 的 batch_progress 事件同样硬编码 `"state": "running"`、`"stages": []`、`"elapsed_sec": 0`（main.rs:60-65）。
**失败场景**:前端批队列在批次完成后请求 batch_status：elapsed_sec/eta_sec 均为 null，无法展示本次耗时；运行中 ETA 永远为空，进度条无剩余时间估算，批量处理大文件时无法预判时长。
**来源维度**:F13-batch-rs

### F-128 [LOW|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:347`
**标题**:files_open_dialog 忽略 multiple 参数（恒多选）
**证据链(claim)**:后端签名 `files_open_dialog(app: tauri::AppHandle, wrapper: State<'_, AppStateWrapper>)` 无 multiple 参数，固定调用 `.blocking_pick_files()`（多选）；而 commands.md 声称“multiple | boolean | 是 | 是否允许多选（后端 blocking_pick_files）”，前端 filesApi.openDialog(multiple) 也按必填参数传参。
**失败场景**:前端 filesApi.openDialog(false) 请求单选，后端仍返回多选文件列表；传入的 multiple 参数被 Tauri 静默忽略，文档参数契约无效。
**来源维度**:F32-api-backend-docs-gap

### F-129 [LOW|PLAUSIBLE] `crates/imgcore-tui/src/commands/operators/mod.rs:82`
**标题**:operators_schema 返回占位元数据：description=op_id、icon/color 空串
**证据链(claim)**:operators_schema 取到 registry 后 `let _ = op;`（mod.rs:82）丢弃算子对象，schema_to_operator_schema 中 `description: op_id.into(), icon: String::new(), color: String::new()`（mod_utils.rs:68-70）——与 operators_list 提供的真实文案/图标（operators_data.rs:45-76 describe/icon_for/color_for）完全脱节；schema 端点给前端的描述就是算子 id 本身，图标与颜色恒为空。
**失败场景**:前端算子详情/参数面板调用 operators_schema 展示算子信息：显示 description 为 "image.exposure" 这类 id 字符串、图标与颜色为空，而同一算子在目录列表（operators_list）中却有真实描述与彩色图标，信息不一致。
**来源维度**:F15-preview-ops-rest

### F-130 [LOW|PLAUSIBLE] `crates/imgcore-tui/src/commands/pipeline.rs:91`
**标题**:pipeline_get_graph 的 pipeline_id 参数被接收但完全忽略
**证据链(claim)**:第 91 行 `_pipeline_id: Option<Uuid>` 下划线前缀形参从未被读取(第 94-98 行恒返回 `state.active_pipeline` 或其默认空图),前端 api.getGraph(pipelineId?) 仍会传入该参数(pipeline.ts:8-9)。
**失败场景**:多管线场景(或前端按 loadPipeline 设置的 pipelineId 请求指定管线图)时,get_graph 无论传什么 id 都返回当前 active_pipeline;请求非活动管线时静默返回错误图,无参数校验也无错误码,前端 loadGraph 得到与预期不符的图而无法察觉。
**来源维度**:F12-pipeline-rs

### F-131 [LOW|PLAUSIBLE] `crates/imgcore-tui/src/commands/pipeline.rs:328`
**标题**:connect 端口名不校验且构建期端口名被静默忽略映射为 0
**证据链(claim)**:重复边检查(第 328-335 行)要求 src/dst/src_port/dst_port 全等;connect_nodes 不校验 source_port/target_port 是否存在于算子声明端口;构建期 execution.rs:41-43 `port_index(meta, name)` 对未知端口名 `unwrap_or(0)`,端口语义在恢复时被丢弃。
**失败场景**:同一对节点以不同(非法)端口名连两条边:绕过 duplicate_edge 与环检测均通过;构建时两条边都映射到 port 0/0,petgraph 生成并行边,目标节点输入被重复连接(入度加倍),多端口算子(crop 等)的端口选择完全失效,执行结果与用户拖线意图不符且无报错。
**来源维度**:F12-pipeline-rs

### F-132 [LOW|CONFIRMED] `frontend/e2e/selectors.ts:137`
**标题**:pluginCardByName 忽略参数返回通用选择器,按名定位为伪实现
**证据链(claim)**:第 137 行 `export const pluginCardByName = (displayName: string): string => SEL.pluginCard;` 参数 displayName 从未被使用(JSDoc 宣称'按显示名定位插件卡片(真实 DOM 无 per-plugin testid,卡片以 display_name 文本区分)'),任何调用都返回同一个 `[data-testid="plugin-card"]` 全量选择器;当前全仓库零调用(死代码)。
**失败场景**:未来 spec 用 pluginCardByName('Tone Curve') 点击插件 → 命中 DOM 中第一个 plugin-card(如 Exposure)→ 参数面板显示错误插件 → 后续 setParam/自检以错误插件执行或误报失败,错误极难排查。
**来源维度**:F26-e2e-infra

### F-133 [LOW|PLAUSIBLE] `frontend/src/api/pipeline.ts:9`
**标题**:pipeline_get_graph/load 返回 PersistedGraph 却声明 PipelineGraph：metadata 恒缺失、节点无 type/data
**证据链(claim)**:api/pipeline.ts:9 "getGraph: (pipelineId?) => api.invoke<PipelineGraph>('pipeline_get_graph', ...)"，但后端返回 PersistedGraph "{ format_version, nodes, edges }"（crates/imgcore-dag/src/persistence.rs:11-18）——没有 metadata 字段。loadGraph 消费 "graph.metadata?.name / graph.metadata?.created_at"（usePipelineStore.ts:249-250）恒为 undefined；节点为 {id,op_id,params,label,enabled,position}，缺少 PipelineNode 必填的 type/data（types/pipeline.ts:5-16）。
**失败场景**:应用启动 init → loadGraph()：已保存管线的名称/创建时间不恢复（恒显示 Untitled、pipelineCreatedAt 重置）；管线节点以无 data 形状进入 store，依赖 node.data 的渲染/参数面板逻辑退化（仅靠 ?. 守卫不崩溃但功能缺失）。
**来源维度**:F11-dto-serde

### F-134 [LOW|PLAUSIBLE] `frontend/src/components/panel/ParamRow.tsx:221`
**标题**:description 渲染被 'tone curve' 标签字符串硬编码过滤,与插件无关
**证据链(claim)**:第221行 `{schema.description && !schema.label?.includes('tone curve') && (...)}` — 通过检查插件 label 是否包含 'tone curve' 字符串来决定是否渲染描述,无任何注释说明或 schema 字段支持
**失败场景**:任何 label 含 'tone curve'(如 'S-curve tone curve' 或未来新增的 'tone curve 2')的插件,其参数描述被无条件隐藏,而同样带描述的其它插件正常显示,行为取决于标签措辞而非数据语义
**来源维度**:F03-components-A

## 附录组 P4 并发竞态与取消失效 — 27 条

### F-135 [HIGH|CONFIRMED] `crates/imgcore-state/src/persist.rs:18`
**标题**:save() 无并发串行化，同一 tmp 文件可被写坏
**证据链(claim)**:persist.rs:16-21：`let tmp = self.path.with_extension("tmp"); fs::write(&tmp, json).await?; fs::rename(&tmp, &self.path).await?;`——所有保存共用同一个 tmp 路径，无锁/无队列。auto_save 每 30 秒 tick（state.rs:104）与命令内同步 save()（如 batch.rs:161、pipeline.rs:113）可并发执行，两个 fs::write 对同一路径 O_TRUNC 截断+交错写入。
**失败场景**:用户连续操作触发命令 save 的同时 auto_save tick 恰好触发：两个 write 交错到同一 tmp 文件（一个截断另一个的未写完内容），rename 后 imgcore-state.json 成为撕裂的非法 JSON——整个持久化状态文件损坏。
**来源维度**:F16-state-main-log

### F-136 [HIGH|CONFIRMED] `crates/imgcore-tasks/src/batch.rs:130`
**标题**:批次并发无互斥：共享 CancelToken/written 被并发批次互相破坏
**证据链(claim)**:BatchScheduler::run 无任何并发防护，errors.rs:10 的 `BatchError::AlreadyRunning` 变体定义了但全仓库无构造点（死代码）；TUI 侧 batch_cancel/batch_pause/batch_resume 均 `let _ = batch_id;`（imgcore-tui/src/commands/batch.rs:218/228/238）——取消/暂停作用于调度器共享 token，与 batch_id 无关。run() 开头 `written.lock()...clear()`（batch.rs:145）清空共享 written 列表。
**失败场景**:批次 A 运行中（前端支持多 job 队列）用户再启动批次 B：B 在 batch.rs:145 清空 A 已跟踪的 written；随后取消 A → A 的 cleanup_written（batch.rs:110-120）发现列表为空，A 已写出的部分产物残留磁盘；同时 cancel A 会使 B 也被取消（共享 token），B 的产物也被删除。
**来源维度**:F22-plugin-sdk-tasks

### F-137 [HIGH|CONFIRMED] `crates/imgcore-tasks/src/batch.rs:145`
**标题**:并发批次共享 written 列表:cancel 清理误删另一批次的输出
**证据链(claim)**:run() 无运行中检查,每批次开头 `written.lock()...clear()`(batch.rs:145)清空共享列表(Arc 共享于 Clone,batch.rs:54),取消时 cleanup_written(batch.rs:110-120)删除列表内全部路径;batch_retry(batch.rs:506 schedule_batch)与运行中批次可同时调度两个并发 run,且 run A 结束时的 self.cancel.reset()(batch.rs:251)会清除用户对 B 的取消标志。
**失败场景**:批次 A 运行中(有文件已写盘),用户对历史批次点 retry → 批次 B 并发启动:B 的 written.clear() 抹掉 A 的跟踪;用户取消 A → A 的 cleanup_written 删除列表里当前内容——即 B 已写出的输出文件(用户成品被删除,数据丢失);反之 A 的 reset() 也可能使 B 的取消失效。
**来源维度**:F17-concurrency

### F-138 [HIGH|CONFIRMED] `crates/imgcore-tui/src/commands/batch.rs:126`
**标题**:批处理输出无 src≠dst 防护:输出目录=源目录时覆盖原始照片
**证据链(claim)**:schedule_batch 第 116-127 行构造 `dst = PathBuf::from(&output_dir).join(filename)`,filename 取源文件 file_name,output_dir 完全由前端传入(batch.rs:209 默认 `".".into()` 即进程 cwd),全程无 canonicalize/相等性检查;imgcore-io/src/registry.rs:43-59 write() 按扩展名直接写目标路径覆盖。源目录/工作目录即输出目录时,处理结果写回并销毁原始文件;batch_cancel 时 batch.rs:113 cleanup_written 再删除这些输出。
**失败场景**:用户将 outputDir 设为源照片所在文件夹(或将 app 启动于照片目录,outputDir 留空)执行 batch_start → 每张源 RAW/JPG 被处理结果截断覆盖,原始数据不可恢复;中途取消还触发 cleanup_written 删除已写输出。
**来源维度**:F23-security

### F-139 [HIGH|CONFIRMED] `crates/imgcore-tui/src/commands/preview.rs:90`
**标题**:预览渲染无去重无上限，preview_cancel 只删状态表不停任务
**证据链(claim)**:preview_request 每次调用都 `tokio::spawn(async move { let result = render_pipeline_for_file(...) })`（preview.rs:90-123），无任何对同一 file_id 在途渲染的检查；preview_cancel 仅 `states.remove(&render_id)`（preview.rs:145-161）；render_pipeline_for_file 内部自建 `let cancel = CancelToken::new()`（commands/pipeline.rs:57），外部取消令牌根本接不进去。前端参数滑杆 50ms 防抖即触发一次 preview_request（frontend/src/stores/usePipelineStore.ts:441-454）。
**失败场景**:拖动曝光/曲线滑杆 2 秒 → 每 50ms 一次 preview_request → 数十个并发完整渲染任务（每个含 800MB 解码 + 全图算子拷贝）同时执行 → 内存与 CPU 尖峰；点击取消后任务继续跑完，CPU 持续满载
**来源维度**:F24-perf-mem

### F-140 [HIGH|CONFIRMED] `crates/imgcore-tui/src/commands/preview.rs:153`
**标题**:preview_cancel 不取消渲染，仅删除簿记条目
**证据链(claim)**:preview.rs:144-161 `preview_cancel` 只做 `states.remove(&render_id)`，没有任何取消信号；实际渲染任务（preview.rs:90-123 → pipeline.rs:render_pipeline_for_file）内部自建 `let cancel = CancelToken::new();`（pipeline.rs:57），从不检查 handle.cancel 或 scheduler cancel。任务照常跑完 CPU 密集解码/执行，随后写 `ps.state = "done"/"error"`（preview.rs:104-119）并照常 `emit_preview_updated`。
**失败场景**:用户对大图触发 preview 后点取消：CPU 渲染继续占满核并跑完，取消后仍收到 preview_updated "ok" 事件、pipeline_state 被写成 done，preview_status 对该 render_id 返回 render_not_found——取消功能完全无效。
**来源维度**:F16-state-main-log

### F-141 [HIGH|CONFIRMED] `crates/imgcore-tui/src/state.rs:90`
**标题**:save() 无串行化:过期快照覆盖新状态+共享 tmp 文件竞争
**证据链(claim)**:save() 先 `let snapshot = self.state.read().clone();` 再 await persister.save(state.rs:90-93);Persister 用共享 tmp 路径 + rename(persist.rs:18-20 `fs::write(&tmp,...); fs::rename(&tmp,&self.path)`);30 秒自动保存(state.rs:101-113)与各修改命令的 save() 并发执行,无任何互斥或版本比较。
**失败场景**:命令修改 state 后 save(快照 S1),自动保存恰在克隆快照后启动并 save(快照 S0):若 S0 的写入晚于 S1 完成 rename,磁盘最终是 S0——修改丢失;自动保存还执行 dirty.store(false)(state.rs:109),清掉脏标志使该修改永不重存;两个 save 同时写同一 imgcore-state.tmp 时交错写可损坏 tmp 并被 rename 为主文件,重启后 load 失败(VersionMismatch 或解析错误)。
**来源维度**:F17-concurrency

### F-142 [HIGH|CONFIRMED] `frontend/src/components/panel/ControlPanel.tsx:110`
**标题**:Override 模式开启后所有参数被禁用且无创建覆盖的入口
**证据链(claim)**:第110行 `disabled={mode === 'inherited' && overrideEnabled}` 使未覆盖参数在 Override 模式下全部禁用;而 `useOverrideStore` 的 `images` 仅由第88行 `setOverride(activeImageId, key, value, originalValue)` 写入,该调用只发生在 widget 的 `onChange`(handleParamChange)里,但禁用的行永远不会触发 onChange;全库 grep 确认 override store 无任何后端预填充路径
**失败场景**:用户在 ContextBar 打开 Override 开关 → 所有参数行 disabled(store 中没有任何覆盖)→ 无法编辑任何参数 → Apply/Reset 按钮出现但空转,覆盖功能整体不可用
**来源维度**:F03-components-A

### F-143 [HIGH|CONFIRMED] `frontend/src/stores/useSettingsStore.ts:29`
**标题**:loadSettings 无任何调用点,设置对话框恒显默认值且保存会覆盖真实配置
**证据链(claim)**:loadSettings 定义于 `loadSettings: async () => { const raw = await settingsApi.get(); ... }`,全仓库无组件调用(唯一引用是 store 内 onSettingsChanged 事件处理器,需后端先发 settings_changed 事件);App.tsx 初始化序列不含 loadSettings。SettingsDialog.tsx:80 直接 `const { settings, setSettings, saveSettings } = useSettingsStore()` 渲染,handleSave 为 `setSettings(local); await saveSettings();`。
**失败场景**:后端已保存非默认配置(如 concurrency=8、输出格式)时打开 Settings 对话框 → 显示的是 store 初始值 DefaultSettings(loadSettings 从未执行);用户点 Save → toBackend(默认值) 整体写回后端,真实配置被静默覆盖为默认值
**来源维度**:F02-stores

### F-144 [MEDIUM|CONFIRMED] `crates/imgcore-plugin/src/host_api.rs:113`
**标题**:host_free_aligned 是 no-op：插件经 alloc_aligned 的内存必然泄漏
**证据链(claim)**:`pub extern "C" fn host_free_aligned(_ptr: *mut std::ffi::c_void) { // No-op in SP1 — see doc above. }`（host_api.rs:113-115）——与 alloc_aligned（host_api.rs:86-96 真实分配）配套的释放函数完全空实现，文档自述 'a plugin that respects the contract will simply leak on shutdown'。
**失败场景**:插件为每张图/每节点通过 host.alloc_aligned 分配缓冲区并调用 free_aligned 释放：内存永不归还，长会话或大图批量场景内存持续增长直至 OOM。
**来源维度**:F22-plugin-sdk-tasks

### F-145 [MEDIUM|CONFIRMED] `crates/imgcore-state/src/persist.rs:19`
**标题**:并发 save 写同一固定 tmp 文件+符号链接跟随,状态文件可撕裂/可被覆盖
**证据链(claim)**:save() 第 18-20 行 `fs::write(&tmp, json)` + `fs::rename` 使用固定路径 `imgcore-state.tmp`(with_extension("tmp")),无 O_EXCL/无锁:每个命令与 30s 自动保存(state.rs:101-113)可并发对同一 inode 交错 truncate+写入;且 fs::write 跟随符号链接——cwd 中预置 imgcore-state.tmp 符号链接即可令每次保存覆盖任意目标文件。
**失败场景**:两个 IPC(如 files_add 与 files_select)同时 save():A truncate 后写入,B truncate 重写,A 继续写入→ rename 后状态文件含交错/截断 JSON;若某次 load 被启用即启动失败;攻击者在应用启动目录预置 symlink 可使任意文件被状态 JSON 覆写。
**来源维度**:F23-security

### F-146 [MEDIUM|CONFIRMED] `crates/imgcore-tasks/src/batch.rs:251`
**标题**:取消后立刻新批次被旧批次残留的取消标志误杀
**证据链(claim)**:共享 CancelToken 只在 run() 的 spawn_blocking 全部完成后才 reset(batch.rs:251 `self.cancel.reset();`),而 batch_start/batch_cancel 是并发 Tauri 命令;cancel() 置位与旧 run 返回之间没有任何互斥,新批次 run() 的 par_iter 在 batch.rs:175 `if cancel_inner.is_cancelled()` 读到 true,全部文件以 Cancelled 失败。
**失败场景**:批次 A 运行中用户点取消(batch_cancel 立即返回 Ok,batch.rs:219-220),随后立即 batch_start 批次 B(或在 A 尚未返回前 batch_retry):B 的每个文件在进入时 `cancel_inner.is_cancelled()==true` → 全部 TaskResult::failure(Cancelled) → B 整体 Err(Cancelled),cleanup_written 删掉 B 刚写出的部分输出(若 B 有文件先跑完),前端显示 B 被取消——用户从未取消 B。
**来源维度**:F17-concurrency

### F-147 [MEDIUM|PLAUSIBLE] `crates/imgcore-tasks/src/parallel.rs:58`
**标题**:并行执行器每节点新建 CancelToken，取消信号无法进入算子
**证据链(claim)**:execute_layer_parallel 收到的 `cancel: &CancelToken` 只在层边界检查（parallel.rs:32-34）；每节点执行用 `let mut ctx = OpContext::new()?;` 生成全新 token（context.rs:57 `cancel: CancelToken::new()`），`ctx.cancel` 从未指向调用方 token；dag 中现成的 execute_node_with_cancel（executor.rs:28-36）未被使用
**失败场景**:用户取消（或批处理中止）时，当前层中最慢的算子运行到结束前取消无效——SDK 文档（context.rs:69-70）承诺的"算子内每 N 像素检查取消"在真实执行路径完全不生效，取消后 UI 仍可能阻塞数十秒/数分钟
**来源维度**:F20-dag-schema

### F-148 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/pipeline.rs:569`
**标题**:pipeline_execute 无并发守卫:重复执行互相覆写状态/事件
**证据链(claim)**:pipeline_execute 在启动前不检查 pipeline_state(第 552-558 行无条件置 running),直接 `tokio::spawn(async move {...})`(第 569 行);完成回调(第 578-593 行)无条件 `ps.state = "done"` 并 emit "ok" 事件。同一 pipeline_state(RwLock)与全局日志游标 PREVIEW_LAST_LOG_SEQ(state.rs:121-147)被所有并发执行共享。
**失败场景**:用户连续两次点击 execute(第一次解码慢、第二次快):第二次先完成置 done 并 emit 新图路径,第一次随后完成将 state 覆写为 done、finished_at 回退并 emit 旧 execution 的陈旧 image_url——前端 onPreviewUpdated(usePipelineStore.ts:515-526)显示旧图;反向时序下若旧任务失败,会把已成功的新执行状态覆写为 error。preview_request(preview.rs:90-123)与 execute 互斥缺失,同样互相覆写。
**来源维度**:F12-pipeline-rs

### F-149 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/pipeline.rs:721`
**标题**:pipeline_logs 按 execution_id 过滤，库层证据日志全被滤掉
**证据链(claim)**:pipeline.rs:715-735 用 `log_buffer.by_execution(execution_id, max)` 过滤日志环，但库层证据点均不携带 execution_id：imgcore-ops-builtin/ops/contrast.rs:84-88 只记 `code="op_process", op_id=%self.id(), duration_ms`；execution.rs:194-225 的 evaluate_start/evaluate_done/evaluate_error 也不带；imgcore-io readers 的 decode_done 同样没有。唯一带 %execution_id 的是 pipeline.rs 自产的 write_done/preview_rendered（73-77 行）两条。
**失败场景**:执行流水线过程中（write_done 尚未发出）调用 pipeline_logs 返回空数组；执行完成后也最多返回 2 条，decode/op_process/encode 的真实处理日志在 pipeline_logs 中永远不可见，日志查询功能近乎空壳。
**来源维度**:F16-state-main-log

### F-150 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/preview.rs:101`
**标题**:preview_status 终态即删除条目，cancel 不真正取消渲染
**证据链(claim)**:渲染成功分支先把状态置终态再立刻删除：`status.state = "done"; status.progress = Some(1.0); ... states.remove(&rid); // Clean up after reading`（preview.rs:95-102）；`preview_cancel` 也只 `states.remove(&render_id)`（preview.rs:145-161），后台 `tokio::spawn` 的 render_pipeline_for_file 无 CancelToken，照常跑完。
**失败场景**:前端（previewApi.status，frontend/src/api/preview.ts:11）轮询某个已完成 render：条目已被删除 → 恒得 render_not_found 错误而非 done 状态，终态永远观测不到；调用 preview_cancel 后渲染任务仍在后台占用 CPU 直至完成，取消操作名不副实。
**来源维度**:F09-invoke-contract

### F-151 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/preview.rs:104`
**标题**:新旧渲染竞态：完成时无 execution_id 校验，旧任务覆盖新任务状态/事件
**证据链(claim)**:preview_request 每次无条件写 `ps.state = "running"`（preview.rs:76）并在任务完成时无条件写 `ps.state = "done"` + emit "ok"（preview.rs:104-107），两个并发渲染任务的完成回调互不校验 execution_id 是否仍是自己的 render_id，且事件按完成顺序到达前端。
**失败场景**:连续两次拖动滑块触发 A（旧参数、慢）与 B（新参数）两个 preview_request：B 先失败 emit "error"，随后 A 才完成 emit "ok"——前端 onPreviewUpdated 按事件顺序最终显示 A 的旧参数图片并置 state=done，用户看到"最新渲染失败但预览显示旧成功结果"；反之 A 完成时 B 仍在渲染，pipeline_status 提前报 done。
**来源维度**:F15-preview-ops-rest

### F-152 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/preview.rs:152`
**标题**:preview_cancel 不终止渲染，取消后仍发 preview_updated ok
**证据链(claim)**:preview_cancel 只做 `states.remove(&render_id)`（preview.rs:152-154），不触碰渲染任务：render_pipeline_for_file 内部 `CancelToken::new()`（pipeline.rs:57）从无任何调用点取消它；spawn 的任务完成后仍无条件 `handle.emit_preview_updated(&app, Uuid::nil(), file_id, "ok", Some(path))`（preview.rs:107）并把 pipeline_state 置 done（preview.rs:104-106）。cancel 也不复位 preview_request 已置的 running 状态（preview.rs:75-80）。
**失败场景**:用户对 30 秒的慢渲染点取消：API 返回 Ok、preview_status 报 render_not_found，但计算继续；期间 pipeline_status 一直报 running；约 30 秒后后端仍推送 preview_updated ok，前端 usePipelineStore.ts:518-522 将 pipelineState 置 done 并显示这张用户已取消的预览图——取消完全是装饰性的。
**来源维度**:F10-event-contract

### F-153 [MEDIUM|CONFIRMED] `frontend/src/stores/useAppStore.ts:181`
**标题**:selectRange 不更新 activeFileId,预览/覆盖目标与选中集不一致
**证据链(claim)**:selectRange 返回 `{ selectedFileIds: range, selectedFileId: toId, mode: 'develop' }`——更新了 selectedFileId 但遗漏 activeFileId;而 selectFile(第 150-175 行)对两种分支都同步写 `activeFileId`。PreviewView.tsx:136/186 用 activeFileId 决定显示的文件(originalImageUrl 与重算目标),ParameterPanel.tsx:67/70 用 activeFileId 绑定覆盖层。
**失败场景**:单击 A(activeFileId=A)→ shift+单击 C → 选中 A..C、selectedFileId=C,但 activeFileId 仍为 A → Preview 显示 A 的原图、参数覆盖作用于 A,而用户的视线焦点与 selectedFileId 都在 C;此时拖动任意参数滑块触发 triggerPreview(activeFileId=A) 预览目标与用户所选范围错位
**来源维度**:F02-stores

### F-154 [MEDIUM|CONFIRMED] `frontend/src/stores/usePipelineStore.ts:439`
**标题**:setNodeParams 50ms 防抖跨节点合并,前一次参数变更永不同步后端
**证据链(claim)**:setNodeParams 内 `pendingParams = { nodeId, params };` 覆盖式存单条,定时器只发最后一条: `const current = pendingParams; ... await pipelineApi.setParams(current.nodeId, current.params); if (fileId && pipelineId) { triggerPreview(fileId, pipelineId); }`。ParameterPanel.tsx:137-141 对每次参数变更都调用 updateNodeParams(仅本地)再 await setNodeParams(防抖)。
**失败场景**:50ms 窗口内先后改两个参数(或两个节点):节点A 改 exposure、随即节点B 改 contrast → pendingParams 被 B 覆盖 → 后端只收到 B 的参数,A 的修改仅存在于本地 nodes(未持久化、未触发预览);若此后未 Ctrl+S 保存,刷新/重启后 A 的修改丢失;即使已保存,后端预览按缺失 A 参数的图计算,previewImageUrl 与本地参数不符
**来源维度**:F02-stores

### F-155 [MEDIUM|CONFIRMED] `fuzz/Cargo.lock:1115`
**标题**:fuzz/Cargo.lock 在 HEAD 处已过期,修复仍在工作区未提交
**证据链(claim)**:git status 显示 `M fuzz/Cargo.lock`;diff 显示已提交版本中 imgcore-tasks 条目缺少 `chrono` 与 `imgcore-ops-builtin` 两个依赖、imgcore-ops-builtin 包整体缺失、另有包缺 `uuid`,而 fuzz/Cargo.toml:26-27 早已声明这些依赖。HEAD 处执行 `cargo build --locked --manifest-path fuzz/Cargo.toml` 会报 "lock file needs to be updated but --locked was passed";cargo-fuzz 默认不带 --locked,每次运行都会静默改写 lock 并留下未提交 diff。且根 Cargo.lock 的 serde 为 1.0.228,与 fuzz lock 的 1.0.229 漂移。
**失败场景**:任何以 --locked 构建 fuzz workspace 的 CI/本地命令失败;不带 --locked 的 fuzz 运行产生非确定性 lock 重写,提交记录与锁文件长期脱节
**来源维度**:F30-deps-config

### F-156 [LOW|PLAUSIBLE] `crates/imgcore-ops-builtin/tests/ops_real_test.rs:127`
**标题**:6 个算子中 4 个只测默认/恒等参数，主参数行为零覆盖
**证据链(claim)**:test_contrast_neutral / test_white_balance_neutral / test_levels_identity / test_tone_curve_identity 全部用默认参数断言恒等输出（`let op = Contrast::new("test"); // Default: contrast=0.0, saturation=0.0 → identity`）。全套件仅 exposure(ev=1.0) 与 crop 使用非默认参数。若 Contrast/WhiteBalance/Levels/ToneCurve 的 process 完全忽略 params，这 4 个测试依然通过。
**失败场景**:Contrast 的 contrast/saturation 参数被忽略、WhiteBalance 的 temp/tint 被忽略——用户拖动滑块输出毫无变化，而 ops_real_test 仍全绿，无法暴露算子主路径失效。
**来源维度**:F27-rust-tests

### F-157 [LOW|PLAUSIBLE] `crates/imgcore-tui/src/commands/batch.rs:177`
**标题**:取消时已写输出被 cleanup 删除，但历史仍把这些项标记为 done/success
**证据链(claim)**:`let cancelled = result.is_err();`（batch.rs:177）之后对 `item.status != "done"` 的项才标 cancelled（batch.rs:183-186），已完成项保留 "done"；但 scheduler 取消路径执行 `self.cleanup_written()`（imgcore-tasks/src/batch.rs:231）删除本批所有已写输出文件——历史/status 中这些项仍显示 success，且 ItemRecord.output_path 从创建起恒为 None（batch.rs:151），用户无从得知文件已被删除。另外 result.is_err() 把 BatchError::Internal（如 spawn_blocking join 失败）也归为 cancelled。
**失败场景**:10 文件批次已成功写出 3 个输出时用户取消：cleanup_written 删除磁盘上这 3 个文件，但 batch_status 仍返回这 3 项 status=success/progress=1.0——前端展示成功而文件已不存在（数据感知层面的丢失）。
**来源维度**:F13-batch-rs

### F-158 [LOW|CONFIRMED] `crates/imgcore-tui/src/commands/batch.rs:301`
**标题**:批次阶段推导被并发预览日志污染:4 阶段提前显示完成
**证据链(claim)**:derive_stages 扫最近 64 条日志 `buffer.recent(64)`(batch.rs:302)后按 code(decode_done/op_process/encode_done/write_done)匹配,不按 batch_id/execution_id 过滤;预览渲染路径在共享日志环写入相同 code(pipeline.rs:73-77 `code = "write_done"` 等)。
**失败场景**:批次 B 运行期间用户触发预览渲染(并发执行路径,pipeline.rs:569 tokio::spawn):预览的 decode_done/encode_done/write_done 落环后,batch_status 的 stages 显示批次 4 阶段全部 done/1.0,而批次实际仍在处理——进度 UI 呈现虚假完成。
**来源维度**:F17-concurrency

### F-159 [LOW|CONFIRMED] `crates/imgcore-tui/src/state.rs:139`
**标题**:preview_updated.logs 与 log_entry 桥双重投递，前端日志重复
**证据链(claim)**:state.rs:139-147 `emit_preview_updated` 用 `self.log_buffer.drain_since(*last_seq)` 收集增量，log_buffer.rs:266-268 的 `spawn_log_bridge` 也从同一环独立 drain 并以 `app_event(log_entry)` 推送——两个消费游标互不消费，同一条目会经两条通道各送达一次。前端 App.tsx:59-79 把两者都 `addMany` 进 useLogStore（useLogStore.ts:36-42 纯 append，无去重）。
**失败场景**:用户在预览期间调整节点参数（每次触发 preview_updated）：事件窗口内落环的每条后端日志先以 log_entry 事件进时间线，随后又被 preview_updated.logs 原样再追加一次——时间线出现成对重复条目。
**来源维度**:F16-state-main-log

### F-160 [LOW|CONFIRMED] `frontend/src/App.tsx:89`
**标题**:StrictMode 下 setupEventListeners 异步竞态导致 app_event 双重订阅
**证据链(claim)**:App.tsx 的 useEffect 未 await 直接调用 `setupEventListeners()`（line 89），而 events.ts 的守卫 `if (unlisten) return;`（line 25）只在 `await api.listen(...)` 解析后才赋值 `unlisten`。StrictMode（main.tsx:12）下 mount→cleanup→mount：cleanup 时 `unlisten` 仍为 null 所以 `teardownEventListeners()` 无操作，两次 in-flight listen 都通过守卫，第一次解析后 `unlisten = fn1`，第二次解析后 `unlisten = fn2` 覆盖 fn1，fn1 永不被 teardown。
**失败场景**:开发环境（StrictMode 恒开，E2E 即在此运行）：每次 App 挂载实际注册两个 app_event 监听器，后端每个事件被处理两次——preview_updated 的日志增量、log_entry 全部重复入 useLogStore（spec §16 的增量断言翻倍）、batch_progress 被二次处理；App 卸载时只拆掉 fn2，fn1 永久泄漏。
**来源维度**:F01-react-hooks

### F-161 [LOW|CONFIRMED] `frontend/src/components/shared/ContextMenu.tsx:90`
**标题**:setTimeout(0) 注册的监听未清引用：StrictMode 下每次打开泄漏一对 window 监听
**证据链(claim)**:`setTimeout(() => { window.addEventListener('mousedown', handleClick); ... }, 0)`（line 90-93），cleanup（line 94-97）只 removeEventListener 而不保存/clearTimeout；StrictMode 的 cleanup 在 0ms macrotask 触发前同步执行 → 首轮监听未注册即被移除，随后 timeout 仍然触发把监听加回 window，永不被移除；第二轮再注册第二对。
**失败场景**:开发环境每右键打开一次 ImageCard 的 ContextMenu（ImageCard.tsx:264 每次打开都挂载），就向 window 泄漏一对 mousedown/keydown 监听（闭包引用已卸载的组件）；多次操作后监听器持续累积，点击/按键触发已卸载组件上的 setContextMenu 与 onClose。
**来源维度**:F01-react-hooks

## 附录组 P5 错误吞噬与静默失败 — 8 条

### F-162 [HIGH|CONFIRMED] `crates/imgcore-color/src/interpolate.rs:81`
**标题**:tetrahedral 插值权重公式错误,颜色输出错误
**证据链(claim)**:权重计算 `let w1 = fr.max(fg.max(fb)) - fr.min(fg.min(fb)); let w2 = fr.min(fg.min(fb));` 后输出 `p0[0]*w0 + p1[0]*w1_val + p2[0]*w2_val + p3[0]*w3`（interpolate.rs:80-90）。正确的四面体权重应为 (1-max, max-mid, mid-min, min)，代码却用了 (1-max, max-min, min, mid)——四权重之和 = 1+mid ≠ 1，不是凸组合。具体验证：LUT size=2，fr=0.5,fg=0.25,fb=0，c000=0,c100=c110=c111=1：代码输出 0*0.5+1*0.5+1*0+1*0.25=0.75，正确四面体重心插值为 0.5。
**失败场景**:任何非零输入调用 tetrahedral(lut, r, g, b)（r≠g≠b 且中值>0 时）→ 输出错误颜色且可能超出 LUT 值域（权重和>1 导致过冲），例如上面 r=0.5,g=0.25,b=0 得到 0.75 而正确值 0.5；权重和 1.25 恒真地违反凸组合性质。
**来源维度**:F21-io-meta-thumb-color

### F-163 [HIGH|CONFIRMED] `crates/imgcore-tui/src/state.rs:108`
**标题**:自动保存吞错且无条件清 dirty，失败后放弃重试导致静默丢数据
**证据链(claim)**:start_auto_save 循环中 `if this.dirty.load(Ordering::Acquire) { let _ = this.save().await; this.dirty.store(false, Ordering::Release); }` —— save() 错误被 `let _` 吞掉，且无论成败 dirty 都被置回 false，保存失败后 30s 周期不再重试该快照。
**失败场景**:磁盘满/目录只读时某次自动保存失败 → dirty 被无条件清 false → 后续自动保存不再触发；若此后用户未再做任何变更即退出应用（或后续命令 save 同样失败），自上次成功保存以来所有更改（图库/管线图/评分）永久丢失且无任何错误提示。
**来源维度**:F18-error-handling

### F-164 [MEDIUM|CONFIRMED] `crates/imgcore-gps/src/providers/google.rs:74`
**标题**:geocode 不检查 status,API 失败静默返回坐标 (0,0)
**证据链(claim)**:`let loc = &json["results"][0]["geometry"]["location"]; let lat = loc["lat"].as_f64().unwrap_or(0.0); let lng = loc["lng"].as_f64().unwrap_or(0.0); Ok(Coordinates { lat, lon: lng })`（google.rs:74-77）——与同文件 reverse_geocode 检查 `status == "OK"`（google.rs:37）不同，geocode 对任何错误响应（REQUEST_DENIED / OVER_QUERY_LIMIT / 无结果）都静默返回 (0.0, 0.0) 成功；baidu.rs:71-72 同样 `unwrap_or(0.0)`。
**失败场景**:地址无效、配额耗尽或 API key 错误时 → 正向地理编码"成功"返回 (0,0)（几内亚湾坐标）并被写入库中，用户得到完全错误的定位且无任何错误提示。
**来源维度**:F21-io-meta-thumb-color

### F-165 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/batch.rs:161`
**标题**:schedule_batch 两处 `let _ = save()` 吞掉持久化错误，批历史/重试计数可丢失
**证据链(claim)**:`handle.dirty.store(true, Ordering::Release); let _ = handle.save().await;`（161 行）与同形代码（197 行）—— 批历史记录（BatchRecord、重试计数）写入失败被静默忽略，与其余 pipeline 命令的 `map_err(|e| api_err!("save_error", ...))` 处理不一致，且与 state.rs 自动保存失败后清 dirty 叠加后不再重试。
**失败场景**:磁盘满时运行批量任务：批处理内存中全部成功，但历史保存静默失败、dirty 被后续自动保存清 false → 重启应用后整个 batch_history 消失，batch_retry 报 batch_not_found，重试计数绕过 spec §9 的 3 次上限限制。
**来源维度**:F18-error-handling

### F-166 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/pipeline.rs:415`
**标题**:pipeline_set_params 非对象 params 静默 no-op 仍返回 Ok
**证据链(claim)**:第 415-419 行 `if let Some(obj) = node.params.as_object_mut() { for (k, v) in params { obj.insert(k, v); } }`——params 非 JSON 对象时整个合并被跳过且命令返回 Ok(第 427 行)。
**失败场景**:图经 pipeline_set_graph 载入(或旧版本持久化)后节点 params 为 null/数组等非对象形态,前端 setNodeParams 调用 set_params 返回成功,前端立即更新本地节点参数并触发 preview;实际后端参数未写入,预览用旧参数渲染,且无任何错误提示。
**来源维度**:F12-pipeline-rs

### F-167 [MEDIUM|CONFIRMED] `frontend/src/utils/schemaToWidget.ts:19`
**标题**:整数参数经 widget→f32 映射丢失整数性,小数入参被后端 as_u64 静默丢弃
**证据链(claim)**:后端 builtin_schemas.rs:201-204 的 crop x/y/width/height 为 integer(min/max),mod_utils.rs:125 对 Slider 统一 step=0.01;usePluginStore.ts:165 `case 'slider': return 'f32'` 把一切数值参数映射为 'f32',使 schemaToWidget.ts:19-24 的 i32/u32 分支永远不可达,滑杆 step 保持 0.01;pipeline.rs:415-419 set_params 对值零校验原样入库;crop_rotate_flip.rs:76-81 `self.params["width"].as_u64()` 对小数返回 None 后回退 img.width()(x/y 回退 0)。
**失败场景**:用户在 crop 宽度数字输入框键入 1920.57(HTML step=0.01 放行)→ 存入 params 后执行时 as_u64()=None → 宽度静默回退为全图宽、x/y 回退 0,用户裁剪设置被静默丢弃,输出图错误。
**来源维度**:F08-utils-infra

### F-168 [LOW|PLAUSIBLE] `crates/imgcore-tui/src/commands/pipeline.rs:59`
**标题**:执行期错误统一误标为 graph_build_error
**证据链(claim)**:第 58-59 行 `execute_built_graph(&mut built, &cancel).map_err(|e| api_err!("graph_build_error", format!("execute failed: {e}")))`——构建错误与执行错误(求值失败/无输出/算子内部错误)共用 graph_build_error 错误码。
**失败场景**:管线执行中算子求值失败(如内存不足、除零、端口数据不匹配),前端收到的错误码为 graph_build_error,无法区分"图结构不可恢复"与"运行期失败",UI 无法据此决定是提示修复连线还是重试,错误信息被错误归类。
**来源维度**:F12-pipeline-rs

### F-169 [LOW|PLAUSIBLE] `frontend/src/components/info/RatingEditor.tsx:70`
**标题**:星级状态不随文件切换同步+色标点击 fire-and-forget 无 catch
**证据链(claim)**:`const [rating, setRating] = useState(currentRating ?? 0)` 只在挂载时取一次,无 useEffect 同步 prop;色标 `onClick={() => filesApi.setRating(fileId, rating, c === colorLabel ? undefined : c)}` 返回的 Promise 无人 await/ catch,失败即未处理 rejection;且点击后 colorLabel 仍来自 props(metadata 不刷新),UI 永不高亮,后端失败也无声。
**失败场景**:查看 rating=5 的文件 A 后切到 rating=0 的文件 B:星标仍显示 5 颗;点第 3 颗星、再点色标时 setRating 失败(后端未就绪)→ console 未处理 rejection,界面无任何变化,用户以为已设置。
**来源维度**:F05-async-errors

## 附录组 P6 测试假绿与门禁失效 — 28 条

### F-170 [HIGH|CONFIRMED] `.github/workflows/ci-e2e.yml:50`
**标题**:E2E CI 不可运行:playwright 跑 0 个 vitest 规格且不构建前端
**证据链(claim)**:第 50 行 `run: npm run test:e2e:ci` 即 package.json 的 `playwright test --config e2e/playwright.config.ts --project=imgcore-e2e`,但 e2e/specs/ 全部 17 个 spec 均 `import { describe, it, expect } from 'vitest'`(helpers/session.ts 亦用 vitest 的 beforeAll/afterEach),无任何 @playwright/test 导入 → playwright 收集 0 测试报 'No tests found';docs/dev/verification.md 自述 'Playwright 无法对 tauri WebView 说话 WebDriver 协议,当前可执行门禁为 vitest'。同时步骤序列(16-50 行)从未执行 `npm run build`(仅 npm ci),新检出无 frontend/dist,第 33 行 `cargo build --release -p imgcore-tui --features tauri-backend` 在 tauri-codegen 处编译期 panic('The `frontendDist` configuration is set to `../../frontend/dist` but this path doesn't exist');且 global-setup.ts:121 spawn 的 WebKitWebDriver 来自 webkit2gtk-driver 包,apt 行(20)未安装。
**失败场景**:任何前端改动 PR → 'Build app' 步 codegen panic 直接失败;即便手工补上 dist,playwright 亦因 0 个测试失败(continue-on-error 后 'Check E2E result' exit 1)→ job 永远红,74 条 E2E 断言从未在 CI 执行,回归全部漏检。
**来源维度**:F29-ci-scripts

### F-171 [HIGH|CONFIRMED] `.github/workflows/release.yml:23`
**标题**:release.yml 不可运行:无 tauri CLI、配置与产物路径皆错
**证据链(claim)**:第 23 行 `run: cargo tauri build` 前无任何 tauri-cli 安装步骤(无 `cargo install tauri-cli` 亦无 npm 全局安装)→ runner 报 'cargo: no such command: tauri';tauri.conf.json 位于 crates/imgcore-tui/(tauri CLI 只查 cwd 与 src-tauri/,仓库根两处皆无);第 29 行上传 glob `crates/imgcore-tui/target/release/bundle/*/` 指向成员 crate 的 target 目录,而 crates/imgcore-tui 是根 workspace 成员(根 Cargo.toml members),无 .cargo/config 重定向,target 目录在 workspace 根,产物实际落在根 target/release/bundle/,该 glob 匹配为空。
**失败场景**:推送 v* tag → 'Build Tauri release' 步必败;即便手工修复 CLI 安装与配置路径,上传与 softprops/action-gh-release 的 files glob(第 34-35 行)也匹配不到任何 bundle → GitHub Release 无任何二进制附件。
**来源维度**:F29-ci-scripts

### F-172 [HIGH|CONFIRMED] `.github/workflows/sanitizers.yml:28`
**标题**:ASAN/TSAN 作业缺 libraw/libheif 依赖,构建必败
**证据链(claim)**:两个 job 仅 `sudo apt-get install -y lcms2-dev`(第 19-21、44-46 行),而第 28/52 行 `cargo +nightly build --workspace --all-targets` 会构建 imgcore-io 默认 features(raw/jxl/avif/heif),libraw-rs 需系统 libraw-dev、libheif-rs 需系统 libheif-dev → 编译/链接失败;第 34 行与第 58 行的测试步永远执行不到。
**失败场景**:每周日定时或手动触发 → ASAN 与 TSAN 两个 job 均在 build 步失败,内存/线程安全检测从未真正跑过一次,任何 UB/数据竞争回归无法被该工作流捕获。
**来源维度**:F29-ci-scripts

### F-173 [HIGH|CONFIRMED] `frontend/e2e/monitors/UnexpectedToastMonitor.ts:24`
**标题**:M9 期望集合与真实 DOM 无法匹配:首条 toast 即误触发并杀死 watchdog
**证据链(claim)**:第 21-22 行把每条 toast 的 testid 读成自身 `[data-testid="toast-item"]` 的值,而 src/components/shared/Toast.tsx:87 所有 toast 共用同一个 `data-testid="toast-item"`(无唯一 id);`markExpectedToast(_page, testid)`(第 13 行)加入的是调用方指定的任意串,全仓库 grep 确认零调用点。故 `if (!this.expected.has(t))` 对任何 toast 恒真 → 任一 toast(如 imgcore:api-error 派生的 8s 错误 toast,Toast.tsx:110-126)出现即 trigger ANOMALY → forceTerminate → Watchdog.ts:60 `clearInterval(this.heartbeat)` → 本测试剩余时间 M2/M3/M6 轮询全部失效。
**失败场景**:08-errors 等测试故意触发 invoke_error → 'Command failed' toast 挂载 8s → M9 误触发,watchdog.terminated=true、心跳停止;后续真实崩溃/步骤超时不再产生任何告警(告警不进 afterEach 断言,type 为 UNEXPECTED),测试误通过而监控已静默关闭。
**来源维度**:F26-e2e-infra

### F-174 [HIGH|CONFIRMED] `frontend/e2e/playwright.config.ts:6`
**标题**:playwright 配置与 vitest specs 混用:CI 脚本指向必挂的 runner
**证据链(claim)**:playwright.config.ts:6/29 `testDir: './specs'` 指向全部使用 `import { describe, it, expect } from 'vitest'`(如 06-batch.spec.ts:11)的 spec 文件,没有任何 spec 导入 @playwright/test(grep 验证);package.json:16-19 的 test:e2e:playwright/test:e2e:ui/test:e2e:ci 均运行 playwright 加载 vitest 文件,describe/it 在无 vitest worker 状态下调用必抛错;且 `baseURL: 'tauri://localhost'`、screenshot/video/trace 配置对 selenium + tauri-driver(:4444)栈是无效死配置。
**失败场景**:CI 执行 `npm run test:e2e:ci` → playwright 收集 vitest 风格 spec 报错或得到 0 用例 → CI 永久红(或假绿);维护者被误导去改 vitest 侧配置,实际破损的是 runner 混用本身。
**来源维度**:F26-e2e-infra

### F-175 [HIGH|CONFIRMED] `frontend/e2e/specs/05-plugin-override.spec.ts:46`
**标题**:override 测试靠 DOM 解除禁用绕过真实死路
**证据链(claim)**:「set override at image level shows override dot」断言（overrideDot>=1 且值 2.0 持久）只能经测试专用路径达成：真实 UI 中覆盖模式下所有 inherited 参数行被禁用（ControlPanel.tsx:110 `disabled={mode === 'inherited' && overrideEnabled}`，SliderWidget/NumberWidget/BoolWidget 均把 disabled 传给真实 input），用户无法发起首次覆盖；而 actions/pipeline.ts:142-146 在写入前执行 `row?.querySelectorAll('input').forEach((el) => { el.disabled = false; })` 解除禁用，测试才写得进 ev=2.0。断言验证的是 DOM 篡改后的路径而非真实用户路径，掩盖了「覆盖模式下无法创建首个覆盖」的产品缺陷（09-degradation.spec.ts:69-88 同一 setParam 路径同样被掩盖）。
**失败场景**:真实用户在应用内点 override-toggle 开启覆盖模式 → 所有参数行禁用、无法输入 → override 功能 UI 不可用；而 E2E 套件全绿，因为 actions/pipeline.ts:145 的解禁用 hack 是测试独有路径。若移除 hack，测试立即失败，反向证明用户路径是死的。
**来源维度**:F25-e2e-specs

### F-176 [HIGH|CONFIRMED] `frontend/e2e/specs/cycle-1-workflow.spec.ts:28`
**标题**:cycle-1 精确断言 dagNode=1,共享应用下顺序依赖
**证据链(claim)**:T2 与 T3 使用精确相等断言 `expectCount(page, SEL.dagNode, 1)`（第 28、32 行），而 DAG 无任何清空步骤——单应用实例下 10-backend-real FP2 加 2 节点、11-sequence 每轮加 2-3 节点共 3 轮，cycle-1 按字母序在 12-watchdog-self 之后运行，此时图内约 10 个节点；expectCount 经 waitForCount 轮询精确等于 1，永远不可能成立（09 的 clearPipeline 在其前的 spec 内，10/11 又已重新累计）。
**失败场景**:按 include 字母序完整跑一遍套件后，cycle-1 T2/T3 的 expectCount(dagNode,1) 对含约 10 节点的共享 DAG 轮询 5 秒精确相等必失败；该断言只在 DAG 恰好为空时成立，而没有任何代码建立该前置条件。
**来源维度**:F25-e2e-specs

### F-177 [HIGH|CONFIRMED] `frontend/src/components/filmstrip/ImageList.tsx:179`
**标题**:断连重试按钮只 ping 不 loadFiles,图库永久空白
**证据链(claim)**:断连态按钮 `onClick={() => pingBackend()}` 只调 system_ping,不重新执行 loadFiles;而 loadFiles 失败路径是 `catch (e) { console.warn('Failed to load files:', e); }`(useAppStore.ts:112-114)静默吞掉。App.tsx init(102-119)先 loadFiles 再 pingBackend,后端冷启动慢时 loadFiles 必然失败;后端又从不 emit state_changed(events.rs:49 仅枚举声明,全仓无构造点),onStateChanged→loadFiles 永不触发,重连后图库没有任何恢复路径。
**失败场景**:应用随后端同时启动,后端 5 秒后才就绪:init 的 files_list 失败 → 图库空;5s ping 变 connected 后 ImageList 显示'Import images to get started'空态,点 Retry 也只变 connected,文件仍在后端但 UI 永远不加载,必须重启应用。
**来源维度**:F05-async-errors

### F-178 [MEDIUM|CONFIRMED] `.github/workflows/benchmark-nightly.yml:11`
**标题**:benchmark workflow 无依赖安装,cargo bench 必败
**证据链(claim)**:步骤仅有 checkout+rust-toolchain+`cargo bench`(第 9-11 行),无任何 apt 安装;根 Cargo.toml dev-dependencies 含 imgcore-io(默认 features 启用 libraw-rs/libheif-rs),cargo bench 编译根 bench(builtin_ops_bench/dag_bench/io_bench,harness=false)即需系统 libraw/libheif → 构建失败。
**失败场景**:每周日 03:00 定时 → cargo bench 编译 dev-deps 时链接失败,基准数据永远不产出,性能回归无法监控。
**来源维度**:F29-ci-scripts

### F-179 [MEDIUM|CONFIRMED] `.github/workflows/ci-linux.yml:50`
**标题**:ci-linux 'Build Tauri 2' 未启用 tauri-backend,Tauri 零编译
**证据链(claim)**:`cargo check -p imgcore-tui`(第 50 行,ci-windows.yml:41 同)未带 `--features tauri-backend`;imgcore-tui 的 [features] default=[](crates/imgcore-tui/Cargo.toml),main.rs 第 7 行 `#[cfg(feature = "tauri-backend")]` 将 generate_handler 等全部 Tauri 代码门控在该 feature 之后 → 该步实际只检查无 feature 的 lib/二进制桩;CI 中唯一启用 tauri-backend 的 ci-e2e(Build app 步)与 release.yml 均已不可运行(见对应条目)。
**失败场景**:后端 commands/generate_handler 集成引入编译错误 → cargo check 不带 feature 照常通过、CI 全绿 → 错误合并进 main,直到本地 `cargo build --features tauri-backend` 或发布时才暴露。
**来源维度**:F29-ci-scripts

### F-180 [MEDIUM|CONFIRMED] `.github/workflows/fuzz.yml:14`
**标题**:fuzz workflow 缺系统依赖,cargo fuzz run 必失败
**证据链(claim)**:步骤仅有 checkout+dtolnay/rust-toolchain@nightly+`cargo install cargo-fuzz`(第 10-12 行),无任何 apt 安装;fuzz/Cargo.toml 依赖 imgcore-io(path 默认 features:raw→libraw-rs、heif→libheif-rs,见 crates/imgcore-io/Cargo.toml:8-15),libraw-rs/libheif-rs 经 pkg-config 链接系统 libraw/libheif,ubuntu-24.04 runner 上不存在 → 首个 `cargo fuzz run schema_parser`(第 14 行)编译即失败。
**失败场景**:每日 03:00 定时或 workflow_dispatch → 第一个 fuzz target 编译 imgcore-io 时找不到 libraw/libheif → 9 个 target(各 -runs=100000)全部无法执行,模糊测试覆盖率恒为 0,每日定时任务必红。
**来源维度**:F29-ci-scripts

### F-181 [MEDIUM|CONFIRMED] `.github/workflows/fuzz.yml:29`
**标题**:fuzz CI 只跑 12 个注册靶中的 9 个,3 个靶从未执行
**证据链(claim)**:fuzz/Cargo.toml 注册了 12 个 [[bin]](schema_parser…preset_serde),但 fuzz.yml 只有 9 个 `cargo fuzz run` 步骤(第 13-29 行),batch_executor、app_state_persistence、preset_serde 三个靶不在其中;fuzz/corpus/ 与 fuzz/artifacts/ 也只为 6 个靶建目录(color_space_lcms 的 corpus 为空),与从未运行的靶一一对应
**失败场景**:imgcore-state 的 AppState/Preset serde 反序列化路径(含 Uuid/PathBuf 解析)在调度任务中从未被 fuzz,若存在由恶意状态文件触发的 panic(如容量类错误),夜间 fuzz 报告不会发现;声称的 fuzz 覆盖面比注册目标少 25%
**来源维度**:F28-fe-tests-fuzz-bench

### F-182 [MEDIUM|CONFIRMED] `crates/imgcore-plugin/src/permissions.rs:139`
**标题**:权限模型零强制：check() 仅有测试调用，make_host_api 无生产调用方
**证据链(claim)**:permissions.rs:139 `pub fn check(...)` 的调用点全部位于 imgcore-plugin 的单元/集成测试（host_api.rs tests、permissions_test.rs），生产代码（tui/tasks/ops-builtin）零调用；host_api.rs:46 make_host_api 除 OnceLock 内部的 static_host_api（仅测试使用）外无任何生产调用方。manifest.rs:55-59 文档声称 'the host enforces these: any restricted operation must consult this set'，但没有任何宿主侧受限制操作存在，权限位只是被解析、被存进 HostApiV1 后无人问津。
**失败场景**:插件声明 permissions: []（拒绝一切）却用 std::fs 直接读写文件：无任何机制阻止；反过来声明 fs_write 也不会获得任何额外能力——整个权限模型是装饰性的，docs/backend/plugin.md 的沙箱/权限引擎（'插件在运行时尝试执行未被允许的操作，宿主 API 返回 PluginError::PermissionDenied'）完全未实现。
**来源维度**:F22-plugin-sdk-tasks

### F-183 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/state.rs:104`
**标题**:自动保存间隔 30 秒，未满足 spec §7 C17 的 5 秒上限
**证据链(claim)**:实现：`let mut ticker = interval(Duration::from_secs(30));`；SP3 验收清单 item 14 明确“Auto-save (5s) FAIL — Spec §7 C17 requires 'at most 5s of state loss'”并列为未修复项，当前代码仍为 30s。
**失败场景**:进程崩溃时，dirty 置位后未被显式 save 覆盖的变更窗口最长 30 秒，超出规格“最多丢失 5 秒状态”的验收要求。
**来源维度**:F32-api-backend-docs-gap

### F-184 [MEDIUM|CONFIRMED] `frontend/e2e/global-teardown.ts:21`
**标题**:teardown 清理不彻底:detached driver 子进程残留,陈旧 pid 有误杀风险
**证据链(claim)**:global-setup.ts:110 以 `{ detached: true }` 启动 tauri-driver,而 setup 注释(116-117 行)说明 tauri-driver 会自行拉起 native driver(默认 4445);teardown 第 21-28 行仅对三个 pid 发 SIGTERM、不等待退出也不递归清理,4445 子进程残留;且 teardown 不删除 .e2e-state.json——若下次 setup 中途失败未重写 state,陈旧 appPid/driverPid 可能已被系统复用,`process.kill(state.appPid, 'SIGTERM')` 会误杀无关进程。
**失败场景**:前次运行被 SIGKILL 中断 → 残留 WebKitWebDriver 占住 4445 → 下次 tauri-driver 绑定 4445 失败,但 waitForDriver 只查 4444 → setup 报告成功、测试全部以神秘会话错误失败;或 .e2e-state.json 中陈旧 pid 被复用 → teardown 误杀宿主机器上无关进程。
**来源维度**:F26-e2e-infra

### F-185 [MEDIUM|CONFIRMED] `frontend/e2e/specs/08-errors.spec.ts:74`
**标题**:08 循环检测测试未隔离 DAG,断言依赖前序残留
**证据链(claim)**:循环测试未清空 DAG 就直接取 `const [a, b, c] = s.nodes`（第 74 行）——单应用实例跨 spec 串行（vitest 配置 fileParallelism=false），03 的 connect 测试已留下 exposure→tone-curve 边、03-07 共累计约 10 个节点，s.nodes 前三个是前序 spec 的旧节点，预期的「全新 3 节点 a→b→c→a」拓扑从未被执行；'ok,ok,rejected' 结果取决于残留图的偶然拓扑（a→b 可能命中已存在的边），且第 88-92 行 `.react-flow__edge` 数量 ===2 的 DOM 计数把残留边也算入；第 94-99 行 invoke_error 断言直接扫全量流（无 from 窗口），本文件前一测试注入的 invoke_error 即可满足。
**失败场景**:实际运行顺序（00→12, cycle-1…）下 08 执行时 DAG 已含前序 spec 的节点与边：s.nodes[0..2] 为旧节点，connectNodes(a→b) 可能因边已存在被后端拒绝（结果变 'rejected,...'）或重复建边（edge 计数>2），断言通过/失败均与被测的后端循环检测行为无关。
**来源维度**:F25-e2e-specs

### F-186 [MEDIUM|CONFIRMED] `frontend/e2e/specs/09-degradation.spec.ts:24`
**标题**:09 参数持久化断言读全量流,历史条目即满足
**证据链(claim)**:「param change must persist to backend」的断言 `expectPoll(() => ...__E2E_LOG_STREAM.some((e) => e.code === 'invoke_ok' && (e.message ?? '').includes('pipeline_set_params')), ...)`（第 24-31 行）没有像 10/11 那样对测试起点做 slice 窗口——__E2E_LOG_STREAM 是跨 spec 追加的（env.ts: 'append-only 数组（cap 2000）'），04-params 与 07-results 的 setParam 早已产生 message='pipeline_set_params' 的 invoke_ok 条目，断言首次轮询即满足；同文件第 42 行 `expectLogChain(page, [{ code: 'invoke_ok' }])` 的 from 默认 0，App 启动 ping 的 invoke_ok 即可满足。真实覆盖只剩 afterEach 全局 AND。
**失败场景**:若 pipeline_set_params IPC 在本测试中静默失败（无 error 级日志），'without silent degradation' 的显式断言仍因 04/07 的历史条目立即通过，回归无法被该断言捕获。
**来源维度**:F25-e2e-specs

### F-187 [MEDIUM|CONFIRMED] `frontend/e2e/watchdog/ConsoleMonitor.ts:52`
**标题**:M1/M5 经 page.on('console') 注册,适配层 on() 为 no-op,死监控
**证据链(claim)**:ConsoleMonitor.ts:52 与 LogKeywordMonitor.ts:42 均调用 `page.on('console', ...)`,而 adapter.ts:418-420 的 `on(_event, _handler) {}` 为 no-op(WebDriver 无事件订阅),handler 永不执行,ConsoleMonitor.buffer 恒空、M5 的 panic/invoke failed/abort 关键字规则永不匹配。12-watchdog-self.spec.ts:24-25 自证:'M1: console.error 通道……断言通道为空' `expect(buffer.some((e) => e.text.includes('M1 self-test'))).toBe(false)`——自测断言监控器不工作。
**失败场景**:页面 console.error('Rust panic') 或控制台警告出现 → M1/M5 无感知;M5 CRITICAL 级 Rust panic 关键字检测在 WebDriver 栈下形同虚设,崩溃现场不产生任何 terminate 或告警。
**来源维度**:F26-e2e-infra

### F-188 [MEDIUM|CONFIRMED] `frontend/e2e/watchdog/Watchdog.ts:57`
**标题**:terminate 不停止监控也不失败测试;非 DEGRADATION 告警被 afterEach 丢弃
**证据链(claim)**:第 57-69 行 terminate 仅置 terminated 标志 + 清 heartbeat + 调回调;helpers/session.ts:58 回调只是 `console.error(...)`。afterEach 全局断言(session.ts:72-76)只对 `type === '🛑 DEGRADATION'` 的 degradationAlerts 判失败——M3 TIMEOUT、M2 CRITICAL、M9 UNEXPECTED、M7 LOG 等 reason 均无该 type,触发后测试继续运行且可能通过。
**失败场景**:TimeoutWatchdog 步骤超时(composer startStep 默认 15s)触发 TIMEOUT → 仅打一行 console.error,序列继续挂起直至 vitest 60s testTimeout 兜底;步骤级超时机制实际不中止测试,M2 崩溃告警在测试末尾发生也无法使测试失败。
**来源维度**:F26-e2e-infra

### F-189 [MEDIUM|CONFIRMED] `frontend/package.json:56`
**标题**:vite ^5.4.0 与 vitest ^4.1.10 版本冲突,锁内并存 vite 5.4.21 与 8.1.5 双树
**证据链(claim)**:package.json:56 声明 `"vite": "^5.4.0"`、:57 声明 `"vitest": "^4.1.10"`,但 vitest 4.1.10 的依赖与 peer 均为 `"vite": "^6.0.0 || ^7.0.0 || ^8.0.0"`。package-lock.json 被迫解析出双份 vite:`node_modules/vite: 5.4.21`(dev/build 用)与 `node_modules/vitest/node_modules/vite: 8.1.5`(测试用)。实测 `npx vitest run` 输出 `[vite] warning: 'esbuild' option was specified by "vite:react-babel" plugin...` 与 `Both esbuild and oxc options were set. oxc options will be used and esbuild options will be ignored`——@vitejs/plugin-react(peer 范围只到 vite 7)在测试工具链(vite 8/oxc)下其 esbuild JSX 配置被静默丢弃。
**失败场景**:生产构建(esbuild+vite 5)与单测(vite 8+oxc)走不同 JSX/依赖转换路径,plugin-react 配置在测试中被忽略,同一组件在两套工具链下的转译结果可产生分歧,且未来 npm 严格 peer 校验下 npm ci 将 ERESOLVE 失败
**来源维度**:F30-deps-config

### F-190 [LOW|CONFIRMED] `frontend/e2e/playwright.config.ts:13`
**标题**:Playwright HTML 报告产物 e2e-report/index.html 被 git 跟踪,每次 e2e 弄脏工作树
**证据链(claim)**:第 13 行 `['html', { outputFolder: '../e2e-report' }]` 把报告写进仓库目录;frontend/.gitignore 只忽略 `e2e-report/data/` 与 `e2e-report/results.json`,却未忽略 index.html,导致该构建产物被 `git add` 跟踪(当前 git status 即为 ` M frontend/e2e-report/index.html`)。
**失败场景**:每次运行 e2e 后工作树必脏,提交时把旧的测试报告 HTML 连同源码一起入库,报告内容随历史累积过时
**来源维度**:F30-deps-config

### F-191 [LOW|CONFIRMED] `frontend/e2e/specs/06-batch.spec.ts:27`
**标题**:batch-start/stop 仅断言 disabled 侧,单向恒真
**证据链(claim)**:「batch-start button disabled while queue is empty」只断言 `el.disabled === true`（第 27-35 行），从未断言队列非空或批次运行中时按钮变为可用/可点；10-CP8 的 batch-stop 同样只断言 `el.disabled === true`（10-backend-real.spec.ts:300-307），且注释明载 cancel 从未实际触发（batch_start 同步跑完 + CancelToken 一次性）。两个按钮的启用/功能侧在整套件中零覆盖，若按钮被硬编码为永远 disabled（start/cancel 功能整体失效），这些断言依然全绿。
**失败场景**:若 batch-start/batch-stop 因回归被写死为始终 disabled（或 onStart/onCancel 处理器为空实现），06 与 10-CP8 的 disabled===true 断言照常通过，'空队列禁用' 测试无法区分正常禁用与功能整体失效。
**来源维度**:F25-e2e-specs

### F-192 [LOW|PLAUSIBLE] `frontend/e2e/specs/07-results.spec.ts:72`
**标题**:07 输出文件断言可被上轮残留文件满足
**证据链(claim)**:「batch export creates valid output files」对候选路径只做 `existsSync(p)` + `statSync(found).size > 0`（第 71-74 行），无 mtime/本次运行归因/内容校验；global-setup.ts:80-86 只清理 .e2e-run 与 imgcore-state.json，不清理实测落在 frontend/ 的批处理输出文件，跨运行残留的 gradient-1920x1080.jpg 即可满足断言（cycle-1 T4 第 56 行 `expect(candidates.some((p) => existsSync(p))).toBe(true)` 同理；10-FP5 的 expectFileDiffers 也只证明内容异于原图，残留的已处理文件同样异于原图）。
**失败场景**:上一次运行在 frontend/ 留下已处理输出文件；本次运行后端 cwd 变化导致输出写到候选列表之外的目录（或某文件写盘失败），07/cycle-1 的 existsSync 断言仍因残留文件通过，'本批次输出落盘' 未被真正验证。
**来源维度**:F25-e2e-specs

### F-193 [LOW|PLAUSIBLE] `frontend/e2e/specs/11-sequence.spec.ts:94`
**标题**:11 批次指纹计数窗口混入 execute 迟到条目
**证据链(claim)**:批次断言窗口 [b0, now)（第 82-96 行）在 executePipeline 返回（pipeline-status 达 'Completed'）之后才快照 b0，而注释自认'条目经日志桥/进度事件双通道异步投递（main.rs 两个独立 drain 游标——可能迟到或重复）'——本轮的 pipeline_execute 指纹（decode_done/op_process/encode_done/write_done）迟到落入批次窗口，`(c) => c.decode >= n && c.op >= n && c.encode >= n && c.write >= n` 计数无法归因于批次本身，批次可能实际只写盘了 n-1 甚至更少文件而计数仍达标。
**失败场景**:本轮 execute 的 write_done 迟到 1-2 秒落入 b0 之后的批次窗口，恰好补足批次缺失的指纹计数；批次某文件写盘失败时该断言仍可能通过，'每文件指纹' 承诺不成立。
**来源维度**:F25-e2e-specs

### F-194 [LOW|CONFIRMED] `frontend/src/__tests__/components/BatchProgress.test.tsx:21`
**标题**:BatchProgress 测试只查 testid,数值与按钮接线均未断言
**证据链(claim)**:mock 提供 `status: { total: 10, done: 3, success: 2, failed: 0, ... }`,但用例只断言 `batch-stat-completed`/`batch-stat-pending` testid 存在,不校验展示数值(应为 success=2、processing=1、pending=7)与进度条宽度 30%;pause/resume/stop 按钮从未被 fireEvent 点击,pauseBatchV2/resumeBatch/cancelBatchV2 接线(BatchProgress.tsx 第 126-158 行)无任何验证
**失败场景**:组件把 processing 算成负数、进度百分比公式出错,或按钮 onClick 未绑定 store 动作,现有测试全部通过,真实行为缺陷无法暴露
**来源维度**:F28-fe-tests-fuzz-bench

### F-195 [LOW|CONFIRMED] `frontend/src/__tests__/components/FilterBar.test.tsx:20`
**标题**:FilterBar "shows current filterText value" 是恒真断言
**证据链(claim)**:该用例仅 `expect(getByTestId('filter-search')).toBeTruthy();`——与前一个用例完全相同的断言;mock 提供的 `filterText: 'test'` 从未被校验,输入框是否绑定 store 状态无从验证
**失败场景**:FilterBar 搜索框的 value 属性被移除(输入不再回显 filterText),测试依旧通过;store 状态与 UI 脱钩的回归无法被此套件捕获
**来源维度**:F28-fe-tests-fuzz-bench

### F-196 [LOW|CONFIRMED] `frontend/src/__tests__/components/HistogramView.test.tsx:7`
**标题**:HistogramView 唯一测试用永不解约的 mock,只测 loading 态
**证据链(claim)**:`filesApi.histogram: vi.fn().mockImplementation(() => new Promise(() => {})) // never resolves`——mock 永不 resolve/reject;唯一用例只断言 `histogram-loading` testid 存在,HistogramView.tsx 的成功分支(drawHistogram 画布渲染,第 44-47 行)与错误分支(第 52-55 行)不被任何测试执行
**失败场景**:histogram 成功回调被删或绘制逻辑出错,CI 照常通过;该 mock 桩掩盖了组件全部真实契约(请求参数、数据流、错误展示)
**来源维度**:F28-fe-tests-fuzz-bench

### F-197 [LOW|CONFIRMED] `fuzz/fuzz_targets/preset_serde.rs:4`
**标题**:preset_serde 靶错 fuzz PersistedGraph,与 dag_serde 逐字重复
**证据链(claim)**:靶体为 `let _: Result<imgcore_dag::persistence::PersistedGraph, _> = serde_json::from_slice(data);`,diff 证实与 dag_serde.rs 仅差末尾换行;命名为 preset 的靶从未反序列化 `imgcore_state::Preset`(crates/imgcore-state/src/preset.rs),而 Preset 含 Uuid 字段,其反序列化路径只在未入 CI 的 batch_executor.rs 中触及
**失败场景**:Preset JSON(含非法 Uuid 字符串、缺失 metadata 字段)的反序列化行为无任何 fuzz 覆盖;同时 dag/preset 两个靶重复消耗相同输入空间,项目代码中另一类型被完全忽略
**来源维度**:F28-fe-tests-fuzz-bench

## 附录组 P7 持久化与数据丢失 — 11 条

### F-198 [HIGH|CONFIRMED] `crates/imgcore-io/src/writers/standard.rs:45`
**标题**:写入时元数据参数被整体丢弃,EXIF 往返丢失
**证据链(claim)**:StdImageWriter::write 签名 `_meta: &MetaDataBag`（standard.rs:45）全程未使用；DAG 侧 FileOutput::process 直接 `self.registry.write(&self.path, img, &imgcore_meta::MetaDataBag::new())`（nodes.rs:119）传入恒空 bag；JpegXlWriter 也仅 `tracing::debug!("...EXIF tags available but not embedded")`（jxl.rs:99-104）。即解码出的任何 EXIF/IPTC/XMP 在编码输出时全部丢失。
**失败场景**:处理带 EXIF（拍摄时间、镜头、GPS）的 JPEG/RAW → 导出 JPEG/PNG/JXL 后所有元数据消失，用户相册中日期/相机信息全部丢失，编辑历史也无法回写。
**来源维度**:F21-io-meta-thumb-color

### F-199 [HIGH|CONFIRMED] `crates/imgcore-tui/src/main.rs:29`
**标题**:状态持久化只写不读:重启后图库/预设/批历史全部丢失
**证据链(claim)**:启动路径从不调用 AppStateHandle::load():main.rs 第 22-29 行仅 `AppStateHandle::new(state_path)` 后直接 `handle.start_auto_save()`;state.rs:95-99 的 `load()` 全仓库只有 tests/state_test.rs:10 调用。所有命令的 save()(files.rs:78、pipeline.rs:111 等)写穿 imgcore-state.json,但重启后永远不恢复,等价于每次启动都是空库。
**失败场景**:用户添加 100 张照片、保存 5 个预设、跑完批处理 → 重启应用 → 图库/预设/批历史/设置全部清空,state 文件内容继续被新会话覆盖;持久化功能整体失效。
**来源维度**:F23-security

### F-200 [MEDIUM|CONFIRMED] `benches/dag_bench.rs:23`
**标题**:dag_eval_2_nodes 基准每次迭代分配并清零 33MB 图像
**证据链(claim)**:`bench_dag_eval` 的 b.iter 内每轮执行 `let img2 = Arc::new(ImageF32::new(1920, 1080, 4, ColorSpaceTag::LinearRgb).unwrap());`,而 ImageF32::new 走 `AlignedVec::with_capacity_zeroed`(crates/imgcore-buffer/src/image.rs:105),即每轮 1920×1080×4 f32≈33MB 分配+清零,真正被测的 `topo_order`(2 节点图)仅微秒级;文档注释(第 12 行)声称测 "Graph construction + topological ordering cost"
**失败场景**:该基准数值被分配器吞吐主导,topo_order 的亚毫秒级性能退化完全不可见;对照 benchmark-nightly 每周结果做优化决策时得到误导性基线
**来源维度**:F28-fe-tests-fuzz-bench

### F-201 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:61`
**标题**:files_select 每次点选都全量写盘 state JSON
**证据链(claim)**:files_select（files.rs:49-63）设置 active_file_id 后无条件 `wrapper.0.save().await`（files.rs:61）——persist.rs:13-18 为整文件 atomic write（写 tmp + rename）。胶片条每次单击选中照片都触发一次完整状态文件写盘，即使选择未实际变化。
**失败场景**:快速连续点选照片时每次点击产生一次磁盘 I/O（JSON 含全库条目与分组），交互被磁盘等待序列化；大图库下明显卡顿并伴随临时文件频繁创建/重命名。
**来源维度**:F14-files-groups

### F-202 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/presets.rs:61`
**标题**:presets_save/presets_get 与前端 Preset 结构不匹配
**证据链(claim)**:后端 Preset 结构为 `{ id, name, graph, metadata: { created_at, updated_at, description, icon_path } }`（imgcore-state/src/preset.rs:7-19），`presets_save(preset: Preset, ...)`（presets.rs:61）反序列化要求 metadata 字段；前端 Preset 类型却是 `{ id, name, description?, graph, created_at, modified_at }`（frontend/src/api/presets.ts:17-21），`save: (preset: Partial<Preset>) => api.invoke<void>('presets_save', { preset })`。
**失败场景**:前端调用 presetsApi.save({ id, name, description, graph, created_at, modified_at })：载荷缺少必需 metadata 字段 → 后端反序列化失败，保存恒报错；presets_get 返回的 { metadata: {...} } 与前端类型不符，description/created_at 字段前端取不到（presetsApi 在 frontend/src 非测试代码中完全未被调用，属未接线 API）。
**来源维度**:F09-invoke-contract

### F-203 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/state.rs:91`
**标题**:每次命令 save() 整状态克隆 + 全量 JSON 落盘，点选文件也触发
**证据链(claim)**:save() 实现为 `let snapshot = self.state.read().clone(); self.persister.save(&snapshot).await`（state.rs:90-93），Persister 用 `serde_json::to_string_pretty(state)` 全量序列化（imgcore-state/src/persist.rs:12）；files_select 每次调用无条件 save（files.rs:58-63），前端每次点选都 `void filesApi.select(id)`（frontend/src/stores/useAppStore.ts:178），files_add/remove/set_rating/set_tags/pipeline_* 亦然。
**失败场景**:图库 1 万张：每点击一张照片 → 整状态深拷贝 + 数 MB pretty JSON 同步序列化 + 磁盘写（序列化在 async 线程执行），连续翻片时每个 tick 的 UI 响应滞后；频繁操作磁盘写放大
**来源维度**:F24-perf-mem

### F-204 [MEDIUM|CONFIRMED] `frontend/src/components/filmstrip/ImageCard.tsx:165`
**标题**:右键 Remove from Library 只改本地状态不调后端,重载后文件复活
**证据链(claim)**:第165行 `action: () => useAppStore.getState().removeFiles([file.id])` 调用的是 V1 纯本地 action(useAppStore 第78-84行仅过滤数组、无任何 API 调用);而 FilmstripToolbar 第74行用的是 API 版 `removeFilesById`(调用 `filesApi.remove`)
**失败场景**:用户在图片右键菜单点 Remove from Library → 列表瞬间移除 → 后端 state_changed 事件触发 `onStateChanged`→`loadFiles` 重拉,该文件重新出现,删除操作等于没有执行
**来源维度**:F03-components-A

### F-205 [MEDIUM|CONFIRMED] `frontend/src/components/pipeline/PipelineEditor.tsx:108`
**标题**:store→ReactFlow 同步用 toFlowNode 重建节点,丢失 selected 标志致选中高亮消失
**证据链(claim)**:第108行 `setNodes(storeNodes.map(toFlowNode) as Node[])`,而 toFlowNode(第78-90行)不携带 `selected` 字段;该 effect 依赖 `[storeNodes, storeEdges]`,任何 nodes/edges 变更(如 ParameterPanel 参数修改触发 updateNodeParams)都会用全新无 selected 的对象整体替换画布节点
**失败场景**:选中节点 A 后拖动另一个节点或修改任一参数 → store 变更 → 画布上 A 的选中边框/高亮消失,而右侧 ParameterPanel 仍显示 A 的参数,画布与面板选中状态脱节,直到再次点击 A
**来源维度**:F03-components-A

### F-206 [MEDIUM|PLAUSIBLE] `frontend/src/stores/useAppStore.ts:78`
**标题**:removeFiles(V1) 不清理 selectedFileIds,残留幽灵选中
**证据链(claim)**:removeFiles 的 set 只清 activeFileId/selectedFileId: `activeFileId: s.activeFileId && ids.includes(s.activeFileId) ? null : s.activeFileId, selectedFileId: s.selectedFileId && ids.includes(s.selectedFileId) ? null : s.selectedFileId`,完全未触碰 V2 的 `selectedFileIds` Set;对照 removeFilesById(第 135-136 行)有 `const fileIds = new Set(s.selectedFileIds); ids.forEach((id) => fileIds.delete(id));`。而 ImageCard.tsx:165 的 'Remove from Library' 菜单调用的正是 `useAppStore.getState().removeFiles([file.id])`,MultiSelectBar 渲染 `{selectedFileIds.size} images selected` 且其 Batch 按钮调 sendToBatch(读取 selectedFileIds)。
**失败场景**:点击卡片选中(selectedFileIds={id})→ 右键 Remove from Library → removeFiles 删除文件但 selectedFileIds 仍含该 id → MultiSelectBar 继续显示 '1 images selected'(指向已删除文件)→ 点 Batch → sendToBatch 把幽灵 id 发给 startBatchV2 → 后端批处理因文件不存在而失败;期间 'Clear' 按钮也因 size>0 可用并再次触发对不存在文件的 API 删除
**来源维度**:F02-stores

### F-207 [LOW|PLAUSIBLE] `crates/imgcore-tui/src/commands/files.rs:92`
**标题**:files_remove 不清理 active_file_id，持久化悬垂引用
**证据链(claim)**:files_remove（files.rs:89-94）仅 `state.library.remove_file(id);` 后直接 save()，从不检查/清除 `state.active_file_id`；而 files_select 注释（files.rs:46-48）明确承认"active_file_id 指向已删除文件并持久化"是需要修复的 bug（B2），却只修了并发竞态、未覆盖直接删除路径。app_state.rs:55-56 `active_file()` 对已删 id 返回 None。
**失败场景**:选中照片 A 后删除 → 状态文件持久化 active_file_id=A（已删除）；此后 pipeline_execute 报误导性 `no_active_file`（pipeline.rs:547），重启应用后依然如此，直至用户手动重新选择文件。
**来源维度**:F14-files-groups

### F-208 [LOW|CONFIRMED] `crates/imgcore-tui/src/commands/preview.rs:95`
**标题**:preview_status 永远看不到 done 状态:完成条目在置位后立即删除
**证据链(claim)**:成功回调在同一临界区内先 `status.state = "done".into();` 再 `states.remove(&rid); // Clean up after reading`(preview.rs:96-101),期间无任何读方插足;preview_status 在条目不存在时返回 render_not_found(preview.rs:136-141)。
**失败场景**:前端轮询 preview_status:渲染期间看到 'rendering',渲染完成后下一次轮询必然得到 render_not_found 错误而非 'done'——done 状态在 API 上不可观测,轮询型前端无法以 API 判定渲染成功,只能依赖并发的 app_event,与 preview_status 文档契约(返回状态)不符。
**来源维度**:F17-concurrency

## 附录组 P8 核心实现缺陷与性能 — 10 条

### F-209 [HIGH|CONFIRMED] `crates/imgcore-dag/src/scheduler.rs:156`
**标题**:Scheduler 跳过清洁节点时不失效下游缓存，参数变更后下游输出陈旧
**证据链(claim)**:process_node 中 `if !desc.dirty && desc.cached.is_some() { return Ok(()); }` 直接跳过清洁节点；而 set_param（scheduler.rs:124-137）仅将目标节点 `desc.dirty = true`，从不对下游做失效；invalidation.rs:8 的 invalidate_downstream 全仓库无任何调用点（grep 证实仅定义处），executor.rs:50-53 的 evaluate_graph 存在相同跳过逻辑
**失败场景**:Scheduler 图 A→B：首次 evaluate 全部计算；set_param(A, 新参数) 只置脏 A → 第二次 evaluate 中 A 重算、B 被提前跳过返回 Ok → B 缓存停留在旧输出；此后 A 已清洁，每次 evaluate 均跳过 A、B → 下游结果永远不反映 A 的参数变更
**来源维度**:F20-dag-schema

### F-210 [HIGH|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/exposure.rs:78`
**标题**:每个算子整幅深拷贝 f32 图像且图中保留全部中间结果
**证据链(claim)**:exposure/white_balance/tone_curve/contrast 等所有 builtin 算子 process 均执行 `let mut output = (**img).clone();`（exposure.rs:78、tone_curve.rs:111、white_balance.rs:70），ImageF32 derive Clone 即整幅像素深拷贝；且 execute_layer_parallel 每层后 `desc.cached = Some(outputs)`（crates/imgcore-tasks/src/parallel.rs:66-68）把所有节点输出保留在 Graph 中直到 built 析构（PNG 编码之后）。imgcore-buffer 专门提供的 cow_clone_for_write（image.rs:469-485）无任何算子使用。
**失败场景**:50MP 照片跑 4 算子管线：峰值内存 ≈ (输入+每算子输出+最终输出) ≈ 6×800MB ≈ 4.8GB；批处理 8 文件并行 → 38GB+，批量导出大图必然 OOM
**来源维度**:F24-perf-mem

### F-211 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/contrast.rs:172`
**标题**:SSE 路径 contrast<0 时 alpha 通道被污染
**证据链(claim)**:SSE2 分支中 v_rgb 的 alpha 位被 rgb_mask 清零后仍经过仿射变换: `let v_shifted = _mm_sub_ps(v_rgb, v_half); let v_scaled = _mm_mul_ps(v_shifted, v_c_factor); let v_added = _mm_add_ps(v_scaled, v_half);` — alpha 通道变为 0.5-0.5*(1+contrast) = -0.5*contrast,再 `_mm_min_ps(_mm_max_ps(v_added, v_zero), v_one)` 后被 clamp 为正值(contrast<0 时)。随后注释声称 `// arr[3] is 0 from v_contrast (alpha was zeroed)` 并用 `let result = _mm_add_ps(v_final, v_alpha);` 把被污染的 alpha 与原始 alpha 相加,写入结果。标量路径(apply_contrast_sat_scalar,第 197-199 行只遍历 0..rgb)alpha 不动,两路径不一致。
**失败场景**:x86_64 + RGBA 图 + 合法参数 contrast=-0.6(如调暗照片):每个像素 alpha 被抬高 0.3,0.5 透明度图层变成 0.8,半透明合成结果明显错误;单元测试只覆盖 contrast=0.2/0.5 正值,未覆盖此路径。
**来源维度**:F19-ops-builtin

### F-212 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/levels.rs:162`
**标题**:SSE 路径 black_point<0 时 alpha 通道被污染
**证据链(claim)**:与 contrast 同型缺陷:SSE 分支中 `let v_shifted = _mm_sub_ps(v_rgb, v_black); let v_norm = _mm_mul_ps(v_shifted, v_inv);` 使被掩码清零的 alpha 通道变为 -black*inv_range(black<0 时为正),随后第 159-161 行还对其执行 powf,最后 `let result = _mm_add_ps(v_pow, v_alpha);` 把污染值加回原始 alpha;而注释声称 `// arr[3] is 0 (alpha was masked out)`。标量路径(rgb = ch.min(3))alpha 不动。
**失败场景**:pipeline 传入 black_point=-0.15, white=1.0(阴影提亮,set_params 不校验 schema 下限 0.0 故可达),RGBA 图在 x86_64 上每像素 alpha 被抬高约 0.13^gamma,半透明区域变不透明;测试只覆盖 black=0.05/0.1 正值。
**来源维度**:F19-ops-builtin

### F-213 [MEDIUM|CONFIRMED] `crates/imgcore-ops-sdk/src/context.rs:51`
**标题**:OpContext 注释称'零线程池'，rayon num_threads(0) 实际自动选 CPU 数
**证据链(claim)**:context.rs:47-53 注释 '使用零线程的 rayon 线程池初始化；调用者应按需配置并发数'，代码 `rayon::ThreadPoolBuilder::new().num_threads(0).build()`；而 rayon 1.13 源码（rayon-core/src/lib.rs:510-518）明确规定 'If num_threads is 0, or you do not call this function, then the Rayon runtime will select the number of threads automatically... the number of logical CPUs'——即每个 OpContext 实际持有 CPU 数个 worker 线程的池，且 execute_layer_parallel（tasks/parallel.rs:56-61）在每层每个节点内各自 new 一个 OpContext（每图执行创建 节点数×层数 个线程池）。
**失败场景**:一旦某个内置/插件算子使用 ctx.thread_pool.install 做并行计算（trait 公开该字段的既定用途），大图中每节点每层都建立一个 CPU 数个线程的池，线程数随节点数线性爆炸；且上下文注释与实现不符，误导调用方以为池是空置的。
**来源维度**:F22-plugin-sdk-tasks

### F-214 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:153`
**标题**:缩略图逐文件全尺寸解码且同步跑在 async 运行时线程上
**证据链(claim)**:files_thumbnails 的 `for (id, path) in paths { ... thumb_gen.get_or_generate(id, &path, thumb_size, &meta) }`（files.rs:153-159）在 async command 中顺序同步执行，get_or_generate 内部 `image::open(path)`（crates/imgcore-thumb/src/generate.rs:43）以原生全分辨率解码再 resize，无 spawn_blocking、无大小感知解码；且缓存键含 size（cache.rs:10），同一文件请求 tiny/small 两种尺寸即重复两次全尺寸解码。
**失败场景**:首次打开 50 张 24MP 照片的图库：可见区一次性请求 ~50 个缩略图，tokio worker 线程被 50 次全尺寸解码顺序占满（每张 200-500ms，共 10-25s），期间 files_list/pipeline_status 等命令排队 → 界面卡死
**来源维度**:F24-perf-mem

### F-215 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/pipeline.rs:674`
**标题**:pipeline_validate 缺环/算子存在性/参数校验:valid=true 却无法执行
**证据链(claim)**:pipeline_validate(第 614-678 行)仅检查空图、边两端节点存在、node_id 存在,`valid: issues.iter().all(|i| i.severity != "error")`;无成环检测(环检测只存在于 connect_nodes 的 would_create_cycle,set_graph 无校验)、无 op_id 注册表校验、无参数校验。
**失败场景**:经 pipeline_set_graph 载入成环图或含未知 op_id(如 "image.exposuree")的图:pipeline_validate 返回 valid=true,前端显示绿色通过;pipeline_execute 时 build_graph_from_persisted 才报 OperatorNotFound/Cycle(execution.rs:73,77-78),执行失败且错误码误标。validate 与可执行性判定完全脱节。
**来源维度**:F12-pipeline-rs

### F-216 [MEDIUM|CONFIRMED] `frontend/src/components/widgets/CurveWidget.tsx:204`
**标题**:拖拽控制点跨越其他点 x 坐标后 dragIndex 错位
**证据链(claim)**:mousedown 在 `points` 原序中记录 `setDragIndex(i)`(186 行);mousemove 用 `newPoints[dragIndex] = coords; onChange(newPoints.sort((a, b) => a.x - b.x))`(203-205 行)回写;父链路(ParamRow→ControlPanel.handleParamChange→onParamChange)同步更新 value,下一次 mousemove 时 `points` 已是排序后数组,dragIndex 仍指向旧下标 → 拖动的其实是另一控制点。dragIndex 只在 mouseup 才复位。
**失败场景**:曲线 4 点 [{0,0},{0.5,0.5},{0.9,0.3},{1,1}],按住 (0.5,0.5) 拖到 x=0.95:排序后该点移入 index 2,下一次 mousemove 修改的 newPoints[1] 变成 (0.9,0.3) → 光标持续拖动,被编辑的却是另一个点,曲线形状随机跳变。
**来源维度**:F04-components-B

### F-217 [LOW|CONFIRMED] `benches/io_bench.rs:8`
**标题**:io 基准用 4×4 像素 JPEG 夹具,测不到真实解码开销
**证据链(claim)**:夹具 tests/fixtures/sample.jpg 经 file 确认为 "baseline, precision 8, 4x4, components 3"(634 字节);b.iter 内 `rt.block_on(reader.read(black_box(sample_path), &serde_json::json!({})))` 解码的是 16 像素图,dynamic_to_f32(crates/imgcore-io/src/readers/standard.rs:22)只循环 16 次,耗时被 image::open 框架开销和 tokio block_on 支配
**失败场景**:decode_jpeg_std 数值与真实解码(1920×1080+)毫无关联,nightly 基准无法捕捉解码路径的任何回归;这是唯一的 io 基准,产出信号接近噪声
**来源维度**:F28-fe-tests-fuzz-bench

### F-218 [LOW|PLAUSIBLE] `crates/imgcore-tui/src/commands/pipeline.rs:44`
**标题**:渲染缓存丢弃解码元数据:ICC/EXIF 信息不保留
**证据链(claim)**:第 43-44 行 `let (image, _meta) = rt.block_on(registry.read(&file_path))` 将解码返回的 MetaDataBag 丢弃;第 70 行写入时用 `let meta = imgcore_meta::MetaDataBag::new()` 全新空包,`registry.write(&out_path, &output, &meta)`(第 71 行)把 meta 传给 writer(registry.rs:56)。
**失败场景**:输入文件含 ICC 色彩配置(广色域 RAW/HEIF):解码得到 f32 图像与色彩配置,渲染缓存 PNG 以空 MetaDataBag 编码,输出丢失色彩 profile,前端 convertFileSrc 显示预览与实际色彩空间不符;后续批量导出同样受影响。
**来源维度**:F12-pipeline-rs

## 附录组 P9 输入校验缺失(安全与健壮性) — 10 条

### F-219 [HIGH|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:382`
**标题**:files_open_dialog 返回 UUID，前端当路径回灌 files_add
**证据链(claim)**:后端 `files_open_dialog` 内部已把选中文件入库并只返回 `Ok(added)`（files.rs:370-382 `added.push(add_path_to_library(&wrapper, &p).id)`，返回 `ApiResult<Vec<Uuid>>`）；前端将其声明为 `api.invoke<string[]>('files_open_dialog', { multiple })`（frontend/src/api/files.ts:37-38）并把结果当路径：`const paths = await filesApi.openDialog(true); if (paths.length > 0) await addFilePaths(paths);`（frontend/src/components/filmstrip/EmptyState.tsx:41-44、FilmstripToolbar.tsx:63-66），addFilePaths 又调用 `filesApi.add(paths)`（useAppStore.ts:117-119）。
**失败场景**:用户点『Import Images』：真实文件先被后端加入图库；前端再把返回的 UUID 字符串当路径调 files_add，`Path::new("<uuid>")` 生成一批 path 为 UUID 字符串、永远无法解码的垃圾 FileEntry，与真实条目重复入库并持久化到 imgcore-state.json；图库出现重复文件 + 幽灵条目。
**来源维度**:F09-invoke-contract

### F-220 [HIGH|CONFIRMED] `frontend/src/components/filmstrip/FilmstripToolbar.tsx:65`
**标题**:导入双写:files_open_dialog 返回值被当路径再调 files_add
**证据链(claim)**:handleImport 中 `const paths = await filesApi.openDialog(true); if (paths.length > 0) { await addFilePaths(paths); }`——后端 files_open_dialog(crates/imgcore-tui/src/commands/files.rs:347-380)已把所选文件加入图库并 save,返回 `ApiResult<Vec<Uuid>>`(新文件 id);前端把 UUID 当路径传给 files_add → 后端 add_path_to_library 用 `Path::new(uuid字符串)` 无去重建条目(backend files.rs:18-31) → 图库被写入 N 条 path=UUID 的垃圾条目并持久化;files_add 返回的是垃圾条目,前端 append 的也是它们,真实文件要到重启/loadFiles 才可见。辅助证据:importing 状态 `const [importing, _setImporting] = useState(false)` 从未置 true,`disabled={importing}` 恒 false,双击可并发触发。
**失败场景**:用户点 Import 选 3 个文件 → 后端图库新增 3 条真实条目+3 条 path 为 UUID 字符串的垃圾条目,imgcore-state.json 被污染;UI 立即可见 3 个 UUID 名的假文件,真实文件不显示,且每次导入都重复叠加垃圾条目。
**来源维度**:F05-async-errors

### F-221 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/exposure.rs:53`
**标题**:set_params 全量绕过 schema 校验，越界/非法参数后端永不拒绝
**证据链(claim)**:SDK 契约声明 set_params "若参数不合法则返回 SchemaError"（crates/imgcore-ops-sdk/src/image_op.rs:23-24），但 10 个内置算子 set_params 全部为 `self.params = params; Ok(())`；imgcore_schema::validate 在生产代码中零调用（grep 证实仅 crates/imgcore-schema/tests/schema_test.rs 使用）；pipeline_set_params（pipeline.rs:415-417）无校验直接 `obj.insert(k, v)` 合并
**失败场景**:保存/加载含 ev=50（schema 范围 [-10,10]）、gamma=0、contrast=5、tint="abc" 的管线 JSON 静默成功；process 中 `self.params["ev"].as_f64().unwrap_or(0.0)` 兜底或执行越界数学（ev=50 → factor=2^50 → 整图全白剪切），无任何错误上报——审计焦点⑤『前端非法值能否被后端拒绝』答案为否
**来源维度**:F20-dag-schema

### F-222 [MEDIUM|CONFIRMED] `crates/imgcore-ops-builtin/src/ops/white_balance.rs:78`
**标题**:白平衡输出无 clamp,通道值可越界到 >1.0
**证据链(claim)**:`let b_mult = 1.0 - (temp - 6500.0) / 3500.0 * 0.1;` 后 `pixels[start + 2] *= b_mult;` 无任何 clamp(schema 允许 temperature 最大 10000 → b_mult=1.1;最小 2000 → r_mult=0.871、b_mult=1.129),与其他算子(contrast/exposure/levels 均 clamp [0,1])不一致。
**失败场景**:temperature=10000 时蓝色通道 0.9 被乘成 0.99 尚可,但 0.95 变 1.045、直接写 1.0 的像素被 1.1 放大后越界,下游按 [0,1] 假设的算子/编码器出现提前饱和或截断,图像色偏偏移与预期不符。
**来源维度**:F19-ops-builtin

### F-223 [MEDIUM|CONFIRMED] `crates/imgcore-plugin/src/loader.rs:51`
**标题**:插件库文件名由 manifest.name 拼接后可路径逃逸,dlopen 任意库且无签名校验
**证据链(claim)**:loader.rs 第 37-58 行:manifest.json 完全不受信任,第 50-54 行 `format!("lib{}.so", manifest.name)` 拼接库名后 `Library::new(&lib_path)` 直接 dlopen 并调用其导出函数(第 61-70 行),name 含 "../../" 即可逃逸 plugin_dir;无签名/摘要校验。当前仅 imgcore-test-utils 的 e2e 测试可达,应用内未接线。
**失败场景**:插件目录中的恶意 manifest.json 令 name="../../evil" → dlopen 加载 plugin_dir 上级任意 .so,库构造代码在进程内以宿主权限执行;插件系统一旦接入应用即成为任意代码执行通道。
**来源维度**:F23-security

### F-224 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/batch.rs:419`
**标题**:batch_status 按索引序标注实时进度：失败项显示 success、已完结项显示 processing
**证据链(claim)**:实时快照逐项映射用 `} else if idx < p.done {`（batch.rs:419）假定「前 done 项已完成」，但 p.done 只是完成计数，rayon `par_iter()`（imgcore-tasks/src/batch.rs:169）并行下完成顺序与队列索引无关；且 scheduler 在文件 run 完成之后才 `progress.send(... current_file: Some(*file_id))`（imgcore-tasks/src/batch.rs:196-211），batch.rs:417-418 却把该「刚完成文件」标为 processing。
**失败场景**:5 个文件中第 4 个先完成：items[3] 被标 processing（实为已完成）、items[0..2] 中未完成的被强制标 success 且 progress=1.0；若第 0 项实际失败而 done=2，失败项在 idx<2 区间被显示为 success——运行期间逐项状态与真实结果相反，仅聚合计数正确。
**来源维度**:F13-batch-rs

### F-225 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:74`
**标题**:files_add 无存在性校验/规范化/去重，制造幻影条目
**证据链(claim)**:files.rs:72-75 对前端任意路径字符串 `Path::new(p)` 直接入库；add_path_to_library（files.rs:18-31）不检查文件存在、不做 canonicalize；FileLibrary.entries 按随机 UUID 索引（library.rs:50-54），同路径重复添加产生两个独立条目。相对路径原样存储，后续 files_read→registry.read（files.rs:117-123）、缩略图 image::open（generate.rs:43）均按后端进程 CWD 解析。
**失败场景**:files_add(['/nonexistent.jpg']) 返回"成功"条目（size=0）并持久化，胶片条出现死卡片、点击 decode_error；前端提交相对路径（如 'photos/a.jpg'）后后端 CWD 与提交时不同即解码失败；同一文件二次导入（如拖拽+对话框）产生两份条目。
**来源维度**:F14-files-groups

### F-226 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/groups.rs:25`
**标题**:groups_create/add_files 不校验 file_ids 存在性与名称非空
**证据链(claim)**:groups.rs:25 `create_group(&name, &file_ids, color)` 与 groups.rs:99-101 `group.file_ids.insert(fid)` 直接入库；library.rs:87-103 的 create_group 对 file_ids 不做存在性校验、对 name 不做非空校验，任何 UUID 或空串都接受并持久化。
**失败场景**:前端以陈旧/伪造 UUID 建组或加成员 → groups_list 返回引用不存在文件的组；组筛选（ImageList.tsx:77-83）静默显示空结果且无任何错误提示；空字符串 name 生成无名分组。
**来源维度**:F14-files-groups

### F-227 [LOW|PLAUSIBLE] `crates/imgcore-gps/src/coord.rs:20`
**标题**:dms_to_decimal 不校验度数值域,可输出非法经纬度
**证据链(claim)**:`let mut dec = dd.abs() + mm / 60.0 + ss / 3600.0;`（coord.rs:20）——只校验 mm∈[0,59]、ss∈[0,60)，dd 完全不校验：`dms_to_decimal(100.0, 0.0, 0.0, "N")` 返回 Ok(100.0) 而非错误；dd 为 NaN 时也直接透传 NaN。与 validate_lat_lon（coord.rs:50-62）分离但没有任何调用方强制二者配套。
**失败场景**:EXIF GPS 度分秒字段被篡改/损坏（如 dd=100 的纬度）→ 解析"成功"返回 100.0，越界坐标写入元数据/地图显示在无意义位置；依赖该函数的上游若不另行校验则产生非法坐标。
**来源维度**:F21-io-meta-thumb-color

### F-228 [LOW|CONFIRMED] `crates/imgcore-tui/src/commands/pipeline.rs:702`
**标题**:pipeline_status 执行时长 u64 强转存在负数下溢
**证据链(claim)**:第 701-705 行 `(Some(s), Some(f)) => Some((f - s) as u64)`——finished_at/started_at 均为 i64,若 f < s(系统时钟回拨,SystemTime 可回退,now_ms 第 18-23 行直接用墙钟),负差值 `as u64` 变成 1.8e19 级巨大数。
**失败场景**:执行期间系统时钟被回拨(如 NTP 校准),pipeline_status 返回 execution_time_ms 为巨值,前端执行耗时展示崩溃级错误数字,且该值被持久化到日志/UI 无任何钳制。
**来源维度**:F12-pipeline-rs

## 附录组 其他 — 18 条

### F-229 [HIGH|CONFIRMED] `crates/imgcore-tasks/src/batch.rs:170`
**标题**:batch 的 concurrency/retry_count/retry_delay_sec/on_error 参数零使用
**证据链(claim)**:BatchScheduler::run 用 `file_paths.par_iter().map(...)` 全并发执行；四个参数仅存在于 imgcore-state/src/batch.rs:41-53 的定义与默认值，imgcore-tasks 全程未读取（grep 全 crate 无消费点）。而 commands.md batch_start 声称“批处理参数：concurrency / retry_count / retry_delay_sec / on_error（'pause'/'skip'/'continue'）”，batch_params 也返回默认 concurrency:4。
**失败场景**:用户 batch_start({concurrency:1, on_error:'skip', retry_count:0}) 期望串行且失败跳过：实际全部文件同时解码处理（并发=文件数，大批量 RAW 内存耗尽），on_error 三种模式无任何分支，失败既不暂停也不重试。
**来源维度**:F32-api-backend-docs-gap

### F-230 [HIGH|CONFIRMED] `crates/imgcore-tui/src/commands/batch.rs:229`
**标题**:PauseToken 批结束后不复位，下一批次永久卡在暂停等待
**证据链(claim)**:batch_pause 调用 `wrapper.0.batch_scheduler.pause()`（batch.rs:229）置位共享 PauseToken，但 PauseToken 除用户 resume 外无任何复位路径——scheduler run() 只处理 `self.cancel.reset()`（imgcore-tasks/src/batch.rs:251），批结束后不恢复 pause；下一批 run() 中每个文件的闭包在 `while pause.is_paused() && !cancel_inner.is_cancelled() { std::thread::sleep(Duration::from_millis(10)); }`（imgcore-tasks/src/batch.rs:172-174）中无限空转，永不启动任何文件。
**失败场景**:批 A 暂停后用户点击取消（或暂停后 A 自然跑完）→ 批 A 结束但 pause 仍为 true → 启动批 B：所有文件在 10ms 睡眠循环中永久空转，batch_status 恒显示 paused、elapsed 一直增长，必须手动点击 Resume 才能恢复，否则批 B 永不执行。
**来源维度**:F13-batch-rs

### F-231 [HIGH|CONFIRMED] `frontend/src/components/panel/ControlPanel.tsx:73`
**标题**:Override 以 (imageId,paramKey) 为键不含节点维度,同 key 跨节点串值
**证据链(claim)**:第73-77行 `getParamValue` 只按 `activeImageId`+`key` 取覆盖值(`getEffectiveValue(activeImageId, key, defaultValue)`),`setOverride`/`hasOverride` 同样不含 nodeId;ParameterPanel 第87行 Reset 时 `updateNodeParams(selectedNodeId!, { [key]: override.originalValue })` 把记录时的 originalValue 写回'当前选中节点'
**失败场景**:管线中有两个 crop 节点(A width=100, B width=500):在 A 上覆盖 width=400 后选中 B,B 的 width 行被显示为覆盖值 400 且 disabled;B 被 Apply 后写入 400;点 Reset 又把 A 的原始值 100 写进 B 的参数,参数被跨节点污染
**来源维度**:F03-components-A

### F-232 [HIGH|CONFIRMED] `scripts/release.sh:50`
**标题**:release.sh 用根包不存在的 feature 构建必失败
**证据链(claim)**:第 50 行 `cargo build --release --features tauri-backend` 在 workspace 根执行,当前包是根 imgcore(根 Cargo.toml [package] 无任何 [features],且 autolib/autotests/autobenches/autoexamples 全 false、无 targets)→ cargo 报 feature 不存在(或 'no targets specified')直接退出;对照 package.sh:15 的正确写法 `cargo build --release -p imgcore-tui --features tauri-backend`。且该步前未构建前端 dist(第 52 行 `npm run build` 在其之后),第 58 行 `cargo tauri build` 在根目录同样找不到 tauri.conf.json(位于 crates/imgcore-tui/),第 80 行检查的 `crates/imgcore-tui/target/release/bundle` 目录亦不存在(workspace 产物在根 target/)。
**失败场景**:运行 scripts/release.sh patch → 第 41-42 行 sed 已改版本号后,第 50 行 cargo 报错(set -e)中止发布 → 无任何 bundle 产出,且留下未提交的版本改动与脏工作区。
**来源维度**:F29-ci-scripts

### F-233 [MEDIUM|CONFIRMED] `crates/imgcore-plugin/src/loader.rs:37`
**标题**:manifest 文档规范(plugin.toml)与实现(manifest.json)完全不一致
**证据链(claim)**:docs/plugin/manifest.md 规定清单文件必须是 `plugin.toml`（'plugin.toml 必须放置在插件目录的根路径下'，line 15），字段为 [abi] min_version/max_version（line 102-104）、[permissions] allow_fs_read 等布尔（line 151-159），并承诺 `imgcore plugin list/install/uninstall` CLI（line 580-594）与热重载；而实现硬编码读取 `plugin_dir.join("manifest.json")`（loader.rs:37），字段为 abi_min/abi_max（manifest.rs:47-49）、字符串权限 fs_read（permissions.rs:152）；docs/backend/plugin.md 又是另一套 schema（id/min_app_version/entry_points/checksums）。三个文档与实现四方互不一致。
**失败场景**:第三方开发者严格按 docs/plugin/manifest.md 交付 plugin.toml 包：LoaderPlugin::load 读 manifest.json 直接 I/O 报错；即使改名 .json，allow_fs_read 等字段也会因 serde 枚举未知变体解析失败，按文档开发的插件 100% 无法加载。
**来源维度**:F22-plugin-sdk-tasks

### F-234 [MEDIUM|CONFIRMED] `crates/imgcore-schema/src/builtin_schemas.rs:176`
**标题**:saturation/vibrance schema 默认值 1.0 与实现中性值 0.0 冲突
**证据链(claim)**:schema 声明 `"saturation": {"type": "number", "minimum": 0.0, "maximum": 2.0, "default": 1.0}`(vibrance 同),而实现公式为 `let s_factor = 1.0 + saturation;`(contrast.rs:137/191)——实现中 neutral 是 0.0(算子 new() 默认也是 0.0),即 schema 的"默认/中性" 1.0 代入后 s_factor=2.0,输出双倍饱和;且 schema 下限 0.0 使 UI 无法表达去饱和(实现支持 -1.0..0)。
**失败场景**:按 schema 默认值构造的节点(饱和度为 1.0)执行后图像饱和度翻倍,与算子自建默认(0.0=中性)行为不一致;同一 pipeline 在"未动滑块"与"显式 0.0"两种序列化下产生不同像素结果。
**来源维度**:F19-ops-builtin

### F-235 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/batch.rs:302`
**标题**:derive_stages 无 batch 过滤：全局日志环跨批次污染阶段状态
**证据链(claim)**:derive_stages 直接 `let recent = buffer.recent(64);`（batch.rs:302），在全局日志环最近 64 条内 `recent.iter().any(|e| e.code == code)` 匹配，LogEntry 虽有 batch_id/file_id 字段（log_buffer.rs:25-35）却完全不使用；且 io 层发射的 decode_done/encode_done（readers/standard.rs:75、writers/standard.rs:117）只带 format/width/bytes，op_process 只带 node_id，均无可归属标识；预览管线也发射同一批 write_done（commands/pipeline.rs:73）。
**失败场景**:上一个批次（或一次预览）的 write_done/decode_done 仍在 64 条环内时启动新批次：新批次一启动 4 个阶段立即全部显示 done 1.0；文件数少于约 16 个的批次必然读到前一批残留日志，阶段进度与当前批次完全无关。
**来源维度**:F13-batch-rs

### F-236 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/batch.rs:508`
**标题**:retry 对派生批重取当前 active_pipeline，而非记录的图
**证据链(claim)**:batch_retry 以 `record.preset_id`（batch.rs:508）重调度，但派生批（无 preset）记录的是 `id: Uuid::nil()`（batch.rs:87）；schedule_batch 对 nil id 走 `state.active_pipeline.as_ref().ok_or_else(...)` 分支（batch.rs:73-96），从调用 retry 时刻的当前 active_pipeline 重新派生图，记录本身不存图副本。
**失败场景**:用户用派生图跑完批 A 后修改了管线（或清空管线）再点重试：A 的失败项用修改后的新图重跑，结果与原始批不一致；active_pipeline 为空时报 no_active_pipeline 错误；若 A 用的是已删除的命名 preset，则报 preset_not_found，重试无法进行。
**来源维度**:F13-batch-rs

### F-237 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/commands/files.rs:370`
**标题**:对话框导入被前端二次 files_add，产生幻影重复条目
**证据链(claim)**:files_open_dialog 内部已调 add_path_to_library 入库并 save()（files.rs:370-376），返回新条目 UUID 列表；但前端把返回值当路径再走一次导入：`const paths = await filesApi.openDialog(true); if (paths.length > 0) await addFilePaths(paths)`（frontend/src/components/filmstrip/EmptyState.tsx:41-43、FilmstripToolbar.tsx:63-66）→ `filesApi.add(paths)`（useAppStore.ts:119）→ files.rs:72-75 对每个 UUID 字符串再次 add_path_to_library。add_path_to_library 无存在性校验（library.rs:50-54 按 id 索引、无按路径去重）。
**失败场景**:用户经 Import 对话框选 3 张图 → 图库新增 6 个条目：3 个真实 + 3 个 path 为 UUID 字符串的幻影条目（size=0，读取/缩略图必然 decode_error），胶片条出现重复死卡片，状态持久化后被污染；此路径因 WebDriver 无法驱动原生对话框而在 e2e 中从未执行。
**来源维度**:F14-files-groups

### F-238 [MEDIUM|PLAUSIBLE] `crates/imgcore-tui/src/commands/pipeline.rs:173`
**标题**:pipeline_load 不安装 active_pipeline:载入后执行陈旧图
**证据链(claim)**:pipeline_load 只 `Ok(preset.graph.clone())` 返回图,不写入 `state.active_pipeline`(第 157-174 行);前端 loadPipeline(usePipelineStore.ts:295-310)只 set 本地 nodes/edges/pipelineId,从不调用 setGraph(setGraph 仅 undo/redo 与 saveGraph 三处调用,已核实)。
**失败场景**:用户加载预设 B 后不手动保存,直接点执行或参数预览:前端显示 B 的图,后端 active_pipeline 仍是旧图 A;pipeline_execute 读 `state.active_pipeline`(第 537-540 行)执行 A;随后 add_node 等命令也追加到 A 上,前后端图永久分叉,执行结果与界面所见不符。
**来源维度**:F12-pipeline-rs

### F-239 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/log_buffer.rs:266`
**标题**:日志三通道重复投递：同一条目以 log_entry+batch_progress.logs+preview_updated.logs 各推一次
**证据链(claim)**:日志桥（log_buffer.rs:262-271，每 200ms drain_since 自持游标）、batch_progress 桥（main.rs:49-58 自持 last_seq）、preview_updated 游标（state.rs:137-147，PREVIEW_LAST_LOG_SEQ 初始 0）对同一日志环分别用独立游标读取并各自 emit；前端 useLogStore.addMany 无任何去重（useLogStore.ts:36-40）直接追加（App.tsx:67、useBatchStore.ts:384）。
**失败场景**:批处理中一条日志（如 batch_completed，经 main.rs:82-86 on_log 入环）会在 200ms 内以 log_entry 事件、下一帧 batch_progress.logs、以及任一 preview_updated.logs 三种载荷各到达一次，时间线出现 2-3 条重复；且首个 preview_updated 事件因游标初值 0 会把环内最多 512 条历史日志（含启动日志、无关批次的日志）当作『自上次预览以来增量』全量附带，E2E 日志计数断言（commit 6bf996f6 的 spec §16 增量）被虚增。
**来源维度**:F10-event-contract

### F-240 [MEDIUM|CONFIRMED] `crates/imgcore-tui/src/main.rs:50`
**标题**:batch 进度桥遇 broadcast Lagged/Closed 即永久退出，进度事件从此消失
**证据链(claim)**:桥接循环为 `while let Ok(p) = rx.recv().await`（main.rs:50）：tokio broadcast 接收器落后超过通道容量 256 时 recv 返回 Err(Lagged)，循环直接退出、任务永不复生，且没有任何错误日志；对比 batch_status 消费端显式处理 `Err(TryRecvError::Lagged(_)) => continue`（batch.rs:389-394）。
**失败场景**:大批次（数百文件、并发 4）在 webview 繁忙（渲染风暴使 IPC 通道积压、emit 阻塞）时接收器落后 256 条 → 桥任务死亡，此后所有 batch_progress 事件（含日志增量通道）永久停止推送，仅剩 BatchView 的 5s batch_status 轮询维持部分进度显示。
**来源维度**:F10-event-contract

### F-241 [MEDIUM|CONFIRMED] `docs/api/imgcore-api-reference.md:1375`
**标题**:imgcore-api-reference.md 全面过时，与 commands.md 及代码互相矛盾
**证据链(claim)**:该文档声称 files.open_dialog“当前返回此错误：not_implemented — 需要 Tauri plugin-dialog 集成”（L1375）、settings_get 返回 `{"stub": true}`（§6.8）、operators 共 14 个 builtin 算子（§6.2）、pipeline.execute 为“sleep 100ms 模拟计算”（§6.3）、共 56 个命令；而实际 files.rs:347 已用 tauri_plugin_dialog 真实实现、settings.rs:8 返回完整 Settings、main.rs 注册 58 个命令且 pipeline_execute 真实执行。commands.md 自述“58 个命令，以 invoke_handler 注册为准”，两份官方 API 文档对同一命令的陈述直接冲突。
**失败场景**:按 imgcore-api-reference.md 开发或核对 IPC 契约（如预期 files.open_dialog 返回 not_implemented、按 56 命令清单核对），与真实行为不符，产生误导性集成结论。
**来源维度**:F32-api-backend-docs-gap

### F-242 [MEDIUM|CONFIRMED] `frontend/src/components/gallery/GalleryGrid.tsx:59`
**标题**:GalleryGrid 空库挂载时 ResizeObserver 永不建立，列数冻结为 4
**证据链(claim)**:effect 首行 `const node = containerRef.current; if (!node) return;`（line 50-51）在 `files.length === 0` 时提前返回（此时渲染的是无 ref 的空态 div），且依赖数组为 `[],[]`（line 59）——files 从 0 变为非 0 时 effect 不会重跑，observer 永远不会 attach。
**失败场景**:全新启动（后端慢/空库）进入 Library 视图 → 空态渲染，effect 早退；随后拖入或 state_changed 触发 loadFiles 使 files 非空 → 容器已带 ref 但 observer 从未建立 → columnCount 恒为初始 4，窗口缩放也永远不再重算列数，直到切换 mode 强制重挂载。
**来源维度**:F01-react-hooks

### F-243 [MEDIUM|CONFIRMED] `frontend/src/stores/usePipelineStore.ts:521`
**标题**:preview_updated 无 file_id 关联,切换文件后预览显示旧文件渲染图
**证据链(claim)**:onPreviewUpdated 无条件执行 `if (payload.image_url) s.previewImageUrl = payload.image_url;`,而后端 PreviewUpdated 事件 payload 只有 node_id/image_id/status/image_url,不含 file_id(frontend/src/types/events.ts:32-41),前端无法按文件区分;且 preview_request 只在 setNodeParams 的 50ms debounce 回调里触发,捕获的 fileId 是调用时刻的 activeFileId,selectFile(useAppStore.ts:150-179)只调 filesApi.select 不触发任何 preview 重取,previewImageUrl 也从不在文件切换时清空。
**失败场景**:对文件 A 调参数后 2 秒内切到文件 B:50ms 定时器用旧 fileId 发 preview_request,A 渲染完成后 preview_updated 把 A 的图写进 previewImageUrl,预览区在 B 激活下显示 A 的渲染结果;此后 B 永远不触发新渲染,预览持续显示错文件。
**来源维度**:F05-async-errors

### F-244 [LOW|PLAUSIBLE] `crates/imgcore-ops-builtin/src/ops/crop_rotate_flip.rs:78`
**标题**:默认 width/height=0 导致裁剪 0x0 输出或报错
**证据链(claim)**:`let mut crop_w = self.params["width"].as_u64().unwrap_or(img.width() as u64) as u32;` — 算子默认 params 为 `"width": 0, "height": 0`(第 26-27 行),key 存在时取值为 0 而非输入宽度;随后 `crop_w = crop_w.min(img.width() - crop_x)` 得 0,`ImageF32::new(0, crop_h, ...)` 在 imgcore-buffer 中返回 `ImageError::ZeroDimension`,被映射为 `OpError::internal_msg` 使执行失败;即使宽度为 1,也因 `crop_w == img.width()` 恒假而跳过 fast-path。
**失败场景**:YAML/持久化 pipeline 中 crop 节点未显式提供 width/height(依赖默认值)时,执行返回 ZeroDimension 错误;而 schema 默认 1920x1080(builtin_schemas.rs:203-204)若被 UI 写入 params,则 4000x3000 输入图在"未手动裁剪"的默认状态下被静默裁到 1920x1080,丢失约 74% 像素。
**来源维度**:F19-ops-builtin

### F-245 [LOW|CONFIRMED] `crates/imgcore-tui/src/logging.rs:34`
**标题**:dev 模式无终端输出，与文档注释不符
**证据链(claim)**:logging.rs:34-47 `"dev" | "production" => { let file_appender = rolling::daily("logs", "imgcore.log"); ... .with_writer(file_appender).json()`——dev 分支的 fmt layer 只接滚动 JSON 文件，registry 中没有终端 layer；而文件头注释（logging.rs:17-19）写明 `"dev": 终端彩色输出 + 滚动文件 JSON`。实际 dev 下控制台零日志输出。
**失败场景**:开发者以 dev 模式运行 `cargo run -p imgcore-tui --features tauri-backend`：所有 tracing 输出只进 logs/imgcore.log，终端无任何可见日志，与注释承诺的"终端彩色输出"不符，调试信息只能从文件读。
**来源维度**:F16-state-main-log

### F-246 [LOW|CONFIRMED] `frontend/src/utils/format.ts:11`
**标题**:formatBytes 对负数/超 TB 输出 'undefined' 单位,truncate 短 maxLen 反增长
**证据链(claim)**:format.ts:11-12 `Math.floor(Math.log(bytes)/Math.log(k))` 对负数/NaN 得 NaN、对 bytes>1024^4 得 i>4,`sizes[i]` 为 undefined → 输出 'NaN undefined'/'789.2 undefined';truncate:32 对 maxLen<3 时 `slice(0, maxLen-3)` 为负索引截尾再拼 '...',返回串长于原串;且整个 format.ts 六个函数在 frontend/src 内零调用(死代码,无任何 UI 消费其输出)。
**失败场景**:formatBytes(1e30) → '789.2 undefined';formatBytes(-5) → 'NaN undefined';truncate('hello', 2) → slice(0,-1)+'...' = 'hell...'(5+3 字符,超过 2 的限制)。
**来源维度**:F08-utils-infra


---

## 十、审计盲区声明

本报告基于**静态代码阅读与交叉验证**,以下内容不在验证范围内,结论可能低估问题:

1. **未实际运行应用与测试套件**:E2E 断言有效性经代码级验证(恒真/残留依赖/顺序依赖),但未在真实 WebDriver 环境重跑;所有"必然失败"结论基于契约与配置静态分析;
2. **性能为静态估算**:无基准实测(大图内存、解码耗时、渲染吞吐),"性能缺陷"类结论基于代码路径与复杂度;
3. **平台特定行为未验证**:Windows/macOS 路径、vcpkg 依赖链接、tauri 打包行为基于 CI 配置静态推断;
4. **C/C++ 依赖源码未审计**:libraw、lcms2、libjxl 等第三方库内部的正确性不在范围内;
5. **246 条为实例级计数**:同一根因多实例合并后独立问题数更少;报告中模式计数(9 组)已按根因归并;
6. **文档类发现为单 agent 完成**:达成性与指南核对为独立 agent 执行,关键结论与主清单交叉印证(如取消删文件、插件死代码、AVIF 桩均多重命中)。

---

*报告生成:2026-08-02。审查 agent 286 个、工具调用 5849 次、验证驳回 4 条(假阳性率 1.6%)。完整证据链见 `docs/audit-2026-08-02-findings.json`。*
