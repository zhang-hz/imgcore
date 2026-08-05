# PhotoPipeline 全量修复设计（2026-08-04）

> 对照基准：`docs/audit-2026-08-03-report.md`（152 条发现 + 794 条功能核对表，完整数据在
> `/home/gmw/.claude/jobs/c362318a/tmp/review1_findings.json` 与 `review2_checked.json`）。
> 目标：全部问题修复，794 表达到真实可验证的完成状态。

## 1. 背景与范围

| 维度 | 决定 |
|---|---|
| 范围 | 152 条审查发现（8 high + 46 medium + 99 low）+ 2 系统性缺口（插件子系统、四级覆盖）+ 426 条未完成核对项（部分 231 / 降级 45 / 桩 6 / 未实现 144） |
| 分解 | P0 冲刺前置 + 依赖驱动三阶段（后端核心 → 前端补齐 → CI/e2e 收尾）× 设计 spec 模块对齐；模块间无依赖可并行 |
| 验收 | 验证矩阵全绿（cargo test / vitest / tsc / e2e / check.sh）+ 每条发现带测试证据 + 终审重跑（独立审查确认无计划外残留） |

## 2. 记账原则（用户决定）

1. **取消「文档化决策 = 标 complete」机制**：未实现的能力一律如实保持「未实现」标记，不虚标。
2. 保持未实现的项目在设计文档/模块内**附决策记录**（依据与理由），终审时如实呈现。
3. 794 表最终反映**真实完成度**，而非 100% 虚标。
4. 判据对齐：终审时与审查方逐项对齐「实现项无残留、未实现项有决策记录」的验收口径。

## 3. 阶段与模块结构

### P0 冲刺（跨层前置，4 项）

| 编号 | 内容 | 对应 high 发现 |
|---|---|---|
| P0-A | `files_set_rating` 契约（rating=0 被拒 / 星级未传 colorLabel 被清空） | 发现 1 |
| P0-B | `pipeline_set_params` 持久化回归（恢复 dirty+save）+ 校验失败回滚 | 发现 2 |
| P0-C | 预览链路 pipelineId 守卫（默认工作流不发预览 / preset 陈旧图 / 静默取消 execute） | 发现 3/4/5 |
| P0-D | `release.yml` beforeBuildCommand npm ENOENT | 发现 8 |

> 系统性缺口（插件、覆盖）不属 P0 冲刺，分别在 Phase 1 B7、Phase 2 F1 完成。

### Phase 1 后端核心（14 模块）

| 模块 | 工作要点 | 主要条目 |
|---|---|---|
| B1 库层日志 execution_id | 库层发射点（node_skipped/params_applied/evaluate_*、decode_done/encode_done、op_process）注入 execution_id，pipeline_logs by_execution 恢复 | #88/#119、BE-226 |
| B2 现有算子修正 | levels 5 滑块（in/out black/white）、white_balance 默认 5500→6500 + 范围[2000,50000]、metadata 写链路、vibrance/saturation 独立算子、crop 自由角度 + auto_crop + aspect_ratio | BE-087/088/091/099/104 |
| B3 设计算子实现 | 14 个全新算子：brightness、shadows_highlights、whites_blacks、hsl、color_balance、split_toning、color_lookup(LUT)、sharpen、denoise、clarity、dehaze、perspective、lens_correction、gaussian_blur、noise、grain、vignette（16 项含列表对齐） | BE-093~108、UI-405/409 |
| B4 算子机制 | ImageOp preview()/resource_estimate 评估、**PREVIEW_MAX_DIM=1920 降采样路径（D16）**、OpContext 进度报告、端口通道数检查、registry 工厂 | BE-109~114 |
| B5 批处理后端 | RAW 默认输出扩展名映射（无 FileOutput 节点时 .CR2→.jpg 写盘）、progress 值域双标统一（轮询 0.0/1.0 vs 事件 100）、retry 上限与 retry_count 脱钩、FileOutput 双写防护、on_error=pause 补发 paused 事件、batch_status 状态推导写回置 dirty、磁盘空间预检、BatchError::Timeout、外部修改快照重试 | 发现 46 条中 batch 相关、GD-131/133/137/140 |
| B7 插件子系统 | **全量接线**：discover/load/lifecycle 状态机、PluginManager、plugin_* 命令（list/install/uninstall/enable/disable/verify）、OpRegistry 并入、**权限强制 + 拒绝审计（D13）**、host_free_aligned 实装、多平台文件名、manifest 对齐 | BE-151~165 |
| B8 编解码 | **PNG 16bit 保真 + TIFF 压缩选择（D3）**、LazyImage/ImageInfo 扩展、Decoder/Encoder 能力子集评估、嵌入式缩略图提取、JXL EXIF 嵌入、AVIF/HEIF 设置消费、RAW 17 种扩展名路由 + 解码参数（去马赛克/白平衡）、mojpeg/渐进式/mmap 保持未实现 | BE-069~082 |
| B9 缩略图 | **pending 去重表（D12）**、**mtime 被动失效（D12）**、优先级调度评估；SHA 目录/索引/文件锁/10GB/生命周期分级/嵌入式缩略图保持未实现 | BE-115~122 |
| B10 任务调度 | **轻量 TaskManager（D4）**：submit/submit_all/cancel/snapshot/wait_for_idle/resize_pool，批处理改造接入；取消传播细化、进度 33ms 去抖；BinaryHeap 优先级队列保持未实现 | BE-123~126 |
| B11 DAG 引擎 | **跨执行缓存（D11）**：执行器保留图实例，参数变更级联失效复用干净节点输出（修 GD-054）；**pipeline_status 返回真实 node_states（D5）**；ValidationEngine 补 ConnectedCheck/PortCompatCheck；NodeKind/NodeState/ExecutionStrategy/DataType/EdgeKind/SubGraph 保持未实现 | BE-128~138、GD-054 |
| B12 持久化与状态 | **会话包 .pps 导出/导入（D1）**、**最近文件列表（D1）**、三层配置 DetectedConfig（cpu_cores/gpu/显示器色彩空间）评估、状态文件路径绝对化；SQLite/FTS/WatchedDirectory 保持未实现 | BE-140~148 |
| B13 GPS/元数据 | **D8 全部实现**：XMP 引擎（解析/序列化）、MetadataEdit 命令（keywords/copyright/GPS 编辑）、MetadataSerializer + .xmp sidecar、MakerNoteRegistry、warnings 字段；**D9 地图**：MapProjection（WGS84/GCJ02/BD09 投影与瓦片坐标）+ 坐标转换层；Geocoder LRU 缓存；隐私剥离评估 | BE-167~175 |
| B14 色彩 | lcms2 保持；**补 Adobe RGB/CIE XYZ/ACEScg 3 空间 + ColorSpaceDefinition 结构（D6）**、L1 LRU 评估；CAM02/TransferFunction/GamutMapper/自研管线保持未实现 | BE-176~184 |
| B15 缓冲/Schema/日志/事件 | 日志目标 stderr/容量 1000/默认 debug 级、thumbnail_ready/log_error 发射源接线、state_kind 三类型、**D10 后端**：Widget 结构定义 + 10 算子显式 widget 声明 + group/order/visible 输出 + WidgetRegistry + VisibilityRule | BE-185~196、BE-203、BE-062~064 |
| B16 命令层残余 | error 码文档同步（在用 23 个 vs 文档 26）、system_info 扩展（cpu_cores/gpu）、presets/status/logs 命令前端消费契约 | BE-067 等 |

### Phase 2 前端补齐（10 模块）

| 模块 | 工作要点 | 条目数 |
|---|---|---|
| F1 覆盖系统四级 | **重建四级模型（high#7）**：All/Template/Group/Image 层级 + activeLevel + 继承链解析 + 表达式编辑器/求值器 + 多选一致性（--/values vary）+ 覆盖菜单/OverrideDot 三态/悬停/键盘（Alt+1..4/F2/Ctrl+Alt+R）+ Preset overrides 持久化 | 28 |
| F2 DAG 编辑 | 右键菜单（Rename/Copy/Duplicate/Validate/Disable/Delete）、粘贴消费（Ctrl+V）、JSON 导出/导入、底部状态栏（节点/边/耗时）、节点 dirty 黄框、node_states 消费（状态色/错误红框/tooltip）、框选、AutoLayout（dagre）、连线视觉（brand 蓝/箭头/端口悬停/非法目标变红）、Backspace、缩放显示、孤立检测、空态引导、Tab 导航、双击添加算子、Shift 范围选择、MiniMap 开关、参数摘要 | 52 |
| F3 控件库（D10 前端） | **widget registry 动态渲染** + 14 控件：Slider 精细模式/双击重置/滚轮、Number 长按加速/Esc/越界拒绝、Enum 过滤、FilePathInput、ColorPicker、CoordinateInput、Curve 右键删点/双击恢复/通道/直方图叠加/五预设、MaskHls、Lensfun、Rectangle、Brush、Custom；分类型防抖表（50/100/300ms 两段式） | 26 |
| F4 预览+参数面板 | 直方图叠加、InfoBar（分辨率/大小/迷你直方图）、网格叠加（三分/对角线/黄金）、裁剪框叠加+双向同步、DPR 处理、四类平移（左键/中键/Shift+滚轮/复位）、缩放预设（Fill/33/50/66/100）+双击 Fit、切换图像复位、对比四模式（Off/LR/TB/Swipe）、全屏工具栏（F/Z/←→）、错误重试按钮、加载态、PanelHeader/PluginHeader 接线、多选占位 | 28 |
| F5 图库/元数据 | 拖放导入、tags 写链路（Set Tags 启用）、自动选中新文件、空白取消选中、Ctrl+Click 模式语义、批量评星/移除、GroupTree/内联输入、Remove from Group、自动分组（EXIF 日期）、luminance 直方图消费、空态 Import 按钮+格式列表、RAW 12 种魔数、右键菜单（Open/Reject/星子菜单）、filter 四档、多选序号、覆盖三态数据流（has_override）、SidebarHeader 接线、**D9 前端**：地图视图组件（InfoPanel 内嵌，Google/Baidu/高德 provider 切换 + WGS84/GCJ02/BD09 坐标转换） | 30 |
| F6 设置/批处理/事件 | **D14 双语言（zh+en，全前端文案 __tr key 化）**、isDirty/未保存提示、重启语义提示表、取消确认、Toast（成功/超时/panic）、batch_params 恢复、Preset 下拉切换、retry_delay 控件、output_dir 设置、队列项点击详情、Reset 按钮、StatusBar 全项（RAM 阈值/位深双模式/进度/脏状态）、重连重拉（files/groups/pipeline/settings）、ping 2s 超时/reconnecting、组件级 useTauriEvent | 67 |
| F7 组件库 | Button 6 变体、StatusDot size、Badge info、ProgressBar（indeterminate/label）、Panel（标题+折叠）、Toolbar（三区对齐）、Modal title/关闭按钮、Suspense Spinner、边界态矩阵（16 格）、AuxView 辅助视图 | 10 |
| F8 键盘体系 | 24+ 绑定：Ctrl+I/O/F、Backspace、Tab/Shift+Tab、/、F/Z/Space/F11、Ctrl+E、?、作用域语义修正（Develop/Library 差异）、e2e 覆盖快捷键 | 10 |
| F9 Stores/架构 | 会话字段（sessionId/startedAt）、跨 store 协议（setMode 重置）、canUndo/canRedo、executionTimeMs、并行启动加载、useTauriCommand、executeWithRetry（指数退避 3 次）、V1 死成员清理、api 死导出清理 | 14 |
| F10 窗口布局 | 窗口 1500×920/min 1280×720/居中、位置/尺寸/最大化持久化、面板宽度/折叠/中央比例持久化+1s debounce、响应式断点（<1024/<600）、淡入淡出动画、Ctrl+B 全折叠、Splitter 键盘（←→/Shift/Home/End）+ARIA+双击吸附、Escape 语义扩展 | 22 |

### Phase 3 CI/e2e/横向收尾（4 模块）

| 模块 | 工作要点 | 条目数 |
|---|---|---|
| C1 CI 质量门禁 | clippy 清零（scheduler.rs:143、interpolate.rs）、cargo fmt 全量、prettier --check 纳入 CI、eslint 5 warning 清零、cargo audit 步骤、coverage ≥80% 阈值、视觉回归基线（Playwright screenshot） | 9 |
| C2 e2e 覆盖补强 | 元数据链路（EXIF 值/直方图/星级持久化）、缩略图真实渲染断言、参数→预览链路、execute 按钮、覆盖四级、键盘、地图视图、语言切换、断连恢复 | — |
| C3 契约/死代码/文档 | H02 13 项契约、H03 死代码（iptc.rs/gamut.rs/schemaToWidget.ts 等）、error 码同步、FileEntry 7 字段（image_info/has_override 后端补齐）、文档漂移修正 | — |
| C4 终审重跑 | 验证矩阵全绿 + 独立审查确认：实现项无残留、未实现项有决策记录 | — |

## 4. 重大决策记录（D1-D16）

| # | 决策 | 结果 | 保持未实现项 |
|---|---|---|---|
| D1 | 状态持久化层 | JSON 保持 + 会话包/最近文件实现 | SQLite、FileFilter/FTS、WatchedDirectory |
| D2 | io mmap | 不实现 | mmap 大文件读取 |
| D3 | 编解码 | image crate + PNG 16bit/TIFF 压缩 | mozjpeg/渐进式/色度采样 |
| D4 | 任务调度 | 轻量 TaskManager 实现 | BinaryHeap 优先级队列 |
| D5 | DAG 状态机 | 不重构 + node_states/ValidationEngine 增量 | NodeKind/NodeState/ExecutionStrategy |
| D6 | 色彩管线 | lcms2 + 补 3 空间/ColorSpaceDefinition | CAM02、TransferFunction、GamutMapper、自研管线 |
| D7 | 缓冲体系 | 不实现 | PixelFormat、BufferPool、多架构 SIMD、毒值填充 |
| D8 | 元数据体系 | 全部实现（XMP/MetadataEdit/sidecar/MakerNote） | — |
| D9 | 地图视图 | 实现：在线地图 Google/Baidu/高德可切换 + WGS84/GCJ02/BD09 坐标转换 | — |
| D10 | Schema/Widget | 后端定义 + 前端动态渲染（Widget 结构/显式声明/registry/14 控件） | Value 类型系统 |
| D11 | 算子缓存 | 跨执行缓存实现 | ResourceEstimator、命中率统计 |
| D12 | 缩略图缓存 | pending 去重 + mtime 被动失效 | SHA 目录/索引/文件锁/10GB/生命周期分级/嵌入式缩略图/优先级 |
| D13 | 插件安全 | 权限强制 + 拒绝审计 | 沙箱、签名校验 |
| D14 | i18n | zh+en 双语言（__tr key 化） | ja 语言 |
| D15 | 管线架构 | 保持全局单管线（UI-1310 如实记录） | per-file 管线 |
| D16 | 预览降采样 | PREVIEW_MAX_DIM=1920 降采样路径实现 | — |

> 保持未实现项的记账：794 表中如实标注「未实现」，随各模块附决策依据；终审与审查方对齐判据。

## 5. 依赖与顺序

```
P0 冲刺 ──► Phase 1 后端（B1→B16，模块间可并行）
                │
                ├─ B7 插件依赖 B3 算子 registry 就绪
                ├─ B13 地图依赖 geocode provider 真实（已真实）
                └─ B11 跨执行缓存是 F2 node_states 消费的前置
                ▼
        Phase 2 前端（F1→F10）
                ├─ F1 覆盖依赖 F3 控件（表达式编辑器/OverrideDot）与 F2 DAG
                ├─ F2 node_states 消费依赖 B11
                └─ F3 控件是 F4 参数面板渲染的前置
                ▼
        Phase 3（C1 CI 门禁 / C2 e2e / C3 契约 / C4 终审）
```

## 6. 验证策略

1. **每工作项**：修复 + 单元/集成测试 + 相关 e2e 断言 + 重跑证据（修复后 `cargo test -p <crate>` 与对应 vitest 文件）。
2. **每阶段末**：全量验证矩阵——`cargo test --workspace`、`npx vitest run`、`npx tsc --noEmit`、`npm run test:e2e`、`bash scripts/check.sh`。
3. **C4 终审**：独立审查（与 08-03 同规模），验收口径：① 152 条发现全部 resolved 且带证据；② 实现项无残留；③ 未实现项有决策记录如实标注。

## 7. 保持未实现项清单（决策附录）

| 项 | 决策依据 |
|---|---|
| SQLite 状态层（BE-142） | JSON 原子写已验证（08-02 修复 234 项），1 万级文件量级性能等同，重写回归风险高于收益 |
| FileFilter/FTS（BE-144） | 前端内存过滤在当前数据量级等效；10000 条 <50ms 无现实压力场景 |
| WatchedDirectory（BE-145） | 自动导入非核心工作流；实现成本（inotify 跨平台）高于收益 |
| mmap（BE-079） | 解码已在 spawn_blocking，UI 不阻塞；性能优化非功能缺陷 |
| mozjpeg/渐进式（BE-069） | 避免新增 C 依赖；image crate 编码等效可用 |
| 优先级队列（BE-124） | 当前无低优先级任务竞争场景（缩略图不走该池） |
| NodeKind/NodeState（BE-128） | dirty/cached 等效语义已验证；状态机 UI 价值由 node_states 增量方案达成 |
| ExecutionStrategy（BE-133） | 无 SkipAndContinue 需求场景（批处理失败项有独立重试机制） |
| DataType/EdgeKind（BE-134） | mask/parameter 端口语义无消费者 |
| CAM02（BE-184） | HDR 宽色域管线当前无场景（无 HDR 输入路径） |
| TransferFunction（BE-177） | lcms2 gamma 幂曲线覆盖当前 sRGB/伽马需求 |
| GamutMapper（BE-180） | lcms2 intent 内部处理等效 |
| PixelFormat/BufferPool/SIMD（BE-185~189） | f32 统一格式为设计意图（解码/编码层已转换）；SSE2 已覆盖 x86 主路径 |
| 毒值填充（BE-190） | 调试构建增强，无功能影响 |
| Value 类型系统（BE-196） | serde_json 透传已验证；动态渲染不依赖类型化 Value |
| 沙箱/签名（BE-161/160） | 本地插件信任模型；权限强制+审计已覆盖核心风险 |
| ja 语言（D14） | 仅 zh/en 为产品语言目标 |
| per-file 管线（UI-1310） | 全局单管线+覆盖系统已覆盖产品语义；改造面最大，风险最高 |

## 8. 附录：426 项 → 模块完整映射

见 `docs/audit-2026-08-04-remediation-inventory.md`（逐条审计明细与模块归属，已入仓）；
每模块完整 item ID 清单在实施计划阶段细化。
