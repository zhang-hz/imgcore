# 2026-08-04 全量修复工作清单（426 项 → 模块归属）

> 来源：`review2_checked.json`（794 条功能核对表中未完成项）。设计文档：`docs/superpowers/specs/2026-08-04-full-remediation-design.md`。

## 模块统计

| 模块 | 名称 | 条目数 |
|---|---|---|
| B2 | 现有算子修正 | 6 |
| B3 | 设计算子实现 | 16 |
| B4 | 算子机制 | 5 |
| B5 | 批处理后端 | 5 |
| B7 | 插件子系统 | 15 |
| B8 | 编解码 | 13 |
| B9 | 缩略图 | 7 |
| B10 | 任务调度 | 4 |
| B11 | DAG 引擎 | 9 |
| B12 | 持久化与状态 | 9 |
| B13 | GPS/元数据 | 9 |
| B14 | 色彩 | 8 |
| B15 | 缓冲/Schema/日志/事件 | 16 |
| B16 | 命令层残余 | 9 |
| F1 | 覆盖系统四级 | 28 |
| F2 | DAG 编辑 | 52 |
| F3 | 控件库 | 26 |
| F4 | 预览+参数面板 | 28 |
| F5 | 图库/元数据 | 30 |
| F6 | 设置/批处理/事件 | 66 |
| F7 | 组件库 | 10 |
| F8 | 键盘体系 | 10 |
| F9 | Stores/架构 | 14 |
| F10 | 窗口布局 | 22 |
| C1 | CI 质量门禁 | 9 |
| **合计** | | **426** |

## 逐条明细

### B2 现有算子修正（6 项）

- **[BE-087]** degraded — 设计 in_black/in_gamma/in_white/out_black/out_white 5 滑块仅实现 3 参数（缺 out_black/out_white），参数名亦不同（black_point vs in_black）——前端按 schema 渲染故无 5 滑块 UI
- **[BE-088]** degraded — temperature 上限 10000K（设计 [2000,50000]）——范围缩窄，高色温场景（>10000K）不可达；默认 5500 ✓
- **[BE-091]** degraded — '读写/传递图像元数据'仅实现读/传递；写路径硬拒——'metadata write requires the codec...'（metadata.rs:93-95）；且 MetaDataBag 在输出节点恒空（nodes.rs:118-122），整链元数据写闭环缺失
- **[BE-099]** partial — 功能真实但以 image.contrast 参数承载，设计要求的独立算子 ID 与 amount 参数形态（[0,100]/[-100,100]）不成立；前端无独立 vibrance/saturation 算子入口
- **[BE-104]** degraded — 相对规格降级：①旋转仅取整到最近 90° 步进(crop_rotate_flip.rs:105)，非自由角度，无 auto_crop；②无 aspect_ratio 预设（schema 仅 x/y/width/height/angle[0,360]/flip_h/flip_v，规格 angle Dial[-180,180] 为负值区间差异）；③裁剪为数值输入非 RectSelector 视觉控件。
- **[BE-226]** partial — Debouncer 无任何调用点（全仓库仅定义+re-export），智能防抖未实际接入预览请求/批处理节流——清单判据（结构+设置字段）满足，但防抖功能本身未生效，属死代码

### B3 设计算子实现（16 项）

- **[BE-093]** missing — 设计算子（ops.md:149-171 整表）均未实现；exposure_schema 注释虽称 'exposure / brightness operator'（builtin_schemas.rs:28）但无独立算子
- **[BE-094]** missing — 无
- **[BE-095]** missing — 无
- **[BE-096]** missing — 无
- **[BE-097]** missing — 无
- **[BE-098]** missing — 无
- **[BE-100]** missing — 设计规格 docs/backend/ops.md:171 列出的 builtin:color_lookup 完全未实现；apply_lut 辅助函数（ops.md:286）亦不存在
- **[BE-101]** missing — 锐化算子完全缺失；10MP<200ms 性能目标无从验证
- **[BE-102]** missing — 降噪算子完全缺失
- **[BE-103]** missing — clarity/dehaze 算子完全缺失
- **[BE-105]** missing — 透视校正完全缺失；10MP<300ms 目标无从验证
- **[BE-106]** missing — 镜头校正完全缺失
- **[BE-107]** missing — 高斯模糊完全缺失（SDK 宏示例 CustomBlur 仅为文档示意）
- **[BE-108]** missing — noise/grain/vignette 滤镜族完全缺失
- **[UI-405]** degraded — 设计规格的 raw_input/transform/colorspace/lut3d/lens_correct/ai_denoise/exif_rw/gps_set/time_shift + 5 编码器（14 个）与实现完全不符：实际为 image.input/output/exposure/tone_curve/levels/white_balance/contrast/crop_rotate_
- **[UI-409]** partial — 功能仅存在于 store；operators_categories（mod.rs:35-56）类别集合与设计不符

### B4 算子机制（5 项）

- **[BE-109]** partial — 与规格差异：①trait 名为 ImageOp 非 Operator，无 preview()/version()/resource_estimate() 方法；②无 PREVIEW_MAX_DIM(1920px) 自动降采样——预览=完整分辨率执行 render_pipeline_for_file(commands/pipeline.rs:105) 后 PNG 落盘，无 preview 专用降采样
- **[BE-111]** partial — ①线程池为 num_threads(1) 单线程占位(context.rs:53-55，F22 注释：算子内部并行由 imgcore-tasks::parallel 统一管理)；②无'每 64 行/256 图块'取消检查机制（仅注释'每 N 像素'，实际仅层边界+进程入口检查）；③规格要求的进度报告未接入——ProgressFn 类型(context.rs:113)定义了但 OpContext 无
- **[BE-112]** partial — ①规格'DAG 连接时检查通道数兼容'未落地：graph.rs connect 只查环不查通道数，is_compatible_with 无调用点（仅 ops-sdk 内部，grep 无引用）；②validate_edge_ports 仅校验端口名是否声明，不校验通道数/色彩空间；③色彩空间转换由 ColorSpace 算子显式处理——该算子存在且真实
- **[BE-113]** partial — 与规格差异：①无 register_builtin/register_plugin/create 工厂实例化——注册的是实例而非工厂（规格 ops.md:349-364）；②无独立 InputOp/OutputOp 辅助 trait，needs_io() 内嵌于 ImageOp(image_op.rs:50-52)；③插件算子未并入 OpRegistry（imgcore-plugin 为独立 CD
- **[BE-114]** partial — ①规格核心的 OpCache（key=参数哈希+输入节点ID+版本号，命中<0.1ms，ops.md:314-325）不存在——NodeCache 仅按 NodeId 缓存，参数变更经脏追踪失效而非哈希键控；②ResourceEstimator/ResourceRequirement 全库无符号，'内存估算供调度器'完全缺失；③无缓存命中率统计

### B5 批处理后端（5 项）

- **[BE-284]** partial — 规格 Run/Stop/Reset 三键中 Reset 缺失（clearQueue 仅存在于 store，无按钮触发）；Run 在 BatchControls、Stop 在 BatchProgress 两个组件而非单控件组
- **[GD-131]** partial — 若管线无 FileOutput 节点且源为 RAW(.CR2 等无 writer 扩展名)，默认输出写盘直接失败；设计示例 DSC_0123.CR2→DSC_0123.jpg 无法由当前实现达成(需依赖管线 FileOutput 节点 destination)
- **[GD-133]** partial — 磁盘空间(≥2 倍估计)与管线合法性(无断连/无循环)验证未实现；输出目录可写仅在执行时以 IoError 暴露
- **[GD-137]** partial — BatchError 无 Timeout 变体、无超时机制(文件超大场景无保护)；'跳过并记录'语义 ✓(错误入 failed 列表+日志+UI 展示)
- **[GD-140]** missing — 处理前快照+外部修改检测+自动重试一次的机制完全未实现

### B7 插件子系统（15 项）

- **[BE-151]** missing — manifest.md 顶部审计标注(2026-08-02)：插件子系统整体未接线——main.rs invoke_handler 无任何插件命令、imgcore-tui Cargo.toml 无 imgcore-plugin 依赖
- **[BE-152]** partial — 设计文档 plugin.toml 为旧规格（manifest.md 审计明确 JSON 为权威）；但 JSON 清单字段仍远少于设计字段集；entry_point 单字符串默认 imgcore_register_nodes，无 operators 声明
- **[BE-153]** partial — architecture.md:265-275 的全局加载锁未实现（dlopen 线程安全声明的防护缺失）；握手双检查(manifest+符号)齐全，但无调用点则永不执行
- **[BE-154]** partial — architecture.md:245-261 的符号契约仅实现 abi_version 一环；register_nodes/init/fini 均为独立函数无编排
- **[BE-155]** partial — 设计 7 权限位 vs 实现 8 位：raw_syscall 无、多了 ui_panel/gpu；architecture.md:319-343 的 HostApiV1 入口检查/审计日志(允许与拒绝均记录)未实现；PermissionRequested 事件无
- **[BE-156]** partial — plugin.md:189-221 的 PluginApi 结构整体缺失；设计'追加函数不破坏 ABI'的 size 版本化机制未实现
- **[BE-157]** missing — lifecycle.rs 仅 init/fini/configure 三次函数调用，无状态流转管理；architecture.md:359-412 全部缺失
- **[BE-158]** missing — architecture.md:414-436 与 552-579 的热重载设计全部未实现
- **[BE-159]** missing — manifest.md:522-565 的发现机制整体缺失；settings 虽有 plugin_directory 字段(settings.rs:52)但无消费点
- **[BE-160]** partial — plugin.md:363-391 的签名与校验和体系未实现；'未签名插件显示未验证警告'无 UI
- **[BE-161]** missing — plugin.md:301-312 的沙箱机制整体缺失；dag watchdog 超时是通用执行预算非插件隔离
- **[BE-162]** partial — plugin.md:412-438 的事件体系缺失；host_log 无 level 之外的任何上下文
- **[BE-163]** partial — architecture.md:494-524 的注册流程仅剩结构定义；无 register_nodes→descriptor→OpRegistry 链路
- **[BE-164]** missing — manifest.md:495-607 的包验证/安装/启停命令全部未实现
- **[BE-165]** partial — manifest.md:400-422 多平台同目录与资源引用仅剩文件名选择一环

### B8 编解码（13 项）

- **[BE-069]** degraded — 非 mozjpeg：image crate JPEG（Cargo.lock 无 mozjpeg/libjpeg-turbo）；渐进式编码不支持（standard.rs:87-99 显式 warn '无法生成渐进式流'）；色度子采样 4:4:4/4:2:2/4:2:0 不可配；96+ 无损模式无（quality 钳制 1-100 standard.rs:75-86）；默认质量 92 ✓；EXIF 嵌
- **[BE-070]** degraded — 编码恒 8bit RGBA（f32_to_rgba8 :14-28）；16bit 输入经 to_rgba8 降为 8bit；压缩级别非 1-9 粒度（仅 none/deflate/默认 :186-191）；隔行编码不支持；APNG 帧列表无；纯 Rust png+miniz_oxide ✓（Cargo.lock png 0.17/0.18 + miniz_oxide）
- **[BE-071]** degraded — 多页 TIFF/BigTIFF（>4GB）不支持（image crate 单页）；压缩算法无选择（LZW/Deflate/PackBits/CCITT Group 4 均不可控，compression 参数仅记录警告 standard.rs:100-105）；无自定义扩展
- **[BE-072]** partial — 编解码真实；但'作为缩略图存储格式之一'未实现——imgcore-thumb/generate.rs:123-152 恒写 JPEG（质量 85），无 WebP 选项
- **[BE-073]** partial — default_avif_quality 设置仅定义（imgcore-state/src/settings.rs:34）无任何编码路径读取——质量只来自节点 params 默认 85；'内置 AVIF 解码/编码实现' ✓（ravif/libheif，F21 移除旧恒失败存根 avif.rs:10-12）
- **[BE-074]** partial — default_heif_quality 无消费者；HEIF 编码为 RGB8（heif.rs:52-66），无 16bit/alpha 路径
- **[BE-075]** partial — default_jxl_effort(7)/default_jxl_distance(1.0) 设置仅定义（imgcore-state/src/settings.rs:32-33）无消费者，writer 用自身默认值；JXL 编码不嵌 EXIF（writers/jxl.rs:99-104 仅日志）
- **[BE-076]** degraded — FormatDetector 仅识别 dng/cr2/nef/arw/raf（format.rs:29-63），Orf/Rw2/Pef/X3f/Gpr（及 CR3 ISOBMFF）无魔数路由，can_read 声明 17 种扩展名（raw.rs:22-47）但注册表按检测名分派（registry.rs:33）到不了；RawDecodeParams 镜头校正/降噪/阴影校正/高光恢复/白平衡全部未实
- **[BE-077]** partial — 8 种去马赛克算法选择（Linear/VNG/PPG/AHD/DCB/AMaZE/Rcd/Lmmse）无任何实现；DecodeParam（输出色彩空间/位深度/去马赛克开关/白平衡/Region/MaxDimension）无对应代码，read 忽略 params
- **[BE-079]** missing — io.md:419-438 设计的 >50MB 自动 mmap 完全未实现；所有读取均为 tokio::fs::read 全量进内存（raw.rs:53、jxl.rs:31、registry read 链）
- **[BE-080]** partial — io.md:518-534 的 open_lazy/LazyImage 与 ImageInfo 结构（帧数/压缩比/内嵌缩略图尺寸等字段）不存在；ImageInfoResponse 仅 width/height/format/bit_depth/color_space 5 字段；'<50ms' 无验证
- **[BE-081]** partial — 设计 Decoder/Encoder 能力子集大量缺失：无 probe/open/decode_resized/read_metadata/decode_region/embedded_thumbnail/progress/set_param（decode 侧仅 read 单方法，params 大多忽略）；encode 侧仅 write，无 quality/set_param/set_metada
- **[BE-082]** missing — EXIF/RAW 内嵌预览缩略图优先提取无实现（近零成本路径缺失）；max_dimension/哈夫曼级跳过（libjpeg-turbo DRI）无实现——大图缩略图成本=全尺寸解码，仅靠 spawn_blocking（files.rs:235,249）与磁盘缓存缓解

### B9 缩略图（7 项）

- **[BE-115]** degraded — 降级点：①ThumbnailSize 实际 16/64/256/1024(size.rs:23-30)，规格 120/240/480/960（thumb.md）；②ThumbFormat 仅 Jpeg 质量 85(generate.rs:147)，无 RawRgba/WebP 变体；③命令层四尺寸命名 tiny/small/medium/large 与规格一致
- **[BE-116]** partial — ①默认预算 100MB 而非规格 500MB（可设置，差异小）；②热(5s)/温(5-60s)/冷条目生命周期分级完全未实现，只有纯 LRU+字节预算；③规格'内存不足按 LRU 淘汰'达成
- **[BE-117]** partial — 与规格差异：①无 SHA-256 前 4 字符两级目录，文件平铺 thumb_{file_id}_{size}.jpg；②无 cache_index.json 索引；③无文件锁（规格'文件锁防多进程并发写入'）——仅有进程内 tmp 后缀+rename 原子性，多进程并发仍可能重复生成；④无磁盘缓存容量上限 10GB 管理
- **[BE-119]** degraded — 三级策略仅实现第三级的简化版：①无嵌入式缩略图提取（thumb.md 第一级）；②无 decoder.decode_resized 定向降采样（第二级），image 0.25 无 set_scale API（generate.rs:109-111 注释自述）；③缩放用 Triangle 而非规格 Lanczos3；④全尺寸解码需 spawn_blocking 包裹（files.rs 已包裹）
- **[BE-120]** missing — 规格'pending 表合并同 key 并发请求，同文件 10 次并发仅 1 次生成'完全未实现——并发同文件 10 次请求会 10 次全尺寸解码（磁盘缓存短路在顺序场景才有效）
- **[BE-121]** missing — 可见性优先级调度完全缺失；前端 filmstrip 请求 medium 尺寸单一档位(useFilmstripStore.ts:121 thumbnailSize:'medium')，无屏幕内/邻近/远处分级
- **[BE-122]** partial — ①无 invalidate_prefix（目录重命名/批量）与 invalidate_all；②无被动失效（读取时校验源文件 mtime+size，热条目 5s 跳过）——磁盘缓存命中后永不校验源文件变化；③CacheStats/命中率无（docs/api/commands.md:682 自述 cache_hit_ratio 恒为 0 如实上报）

### B10 任务调度（4 项）

- **[BE-123]** missing — 任务系统设计完全未按规格落地：无通用任务抽象（TaskHandle/TaskInfo/TaskSnapshot）、无线程池管理（min(num_cpus,16)/设置覆盖/resize_pool）、无 wait_for_idle；仅批处理单场景的 BatchScheduler 可用（并发上限 concurrency 参数，默认 4，非规格线程池语义）
- **[BE-124]** missing — 优先级任务队列完全缺失——批处理按文件列表顺序 par_iter 执行，无优先级概念
- **[BE-125]** partial — ①无 cancel_recursive 递归子任务取消（tasks.md:434——任务系统本就不存在）；②'取消传播延迟<1ms'无基准；③DAG 执行器取消错误为 OpError::InvalidInput("cancelled")(parallel.rs:55,104) 而非规格 ExecError::Cancelled——Scheduler 路径才是 DagError::Cancelled
- **[BE-126]** partial — ①实现用 tokio broadcast 替代规格 crossbeam_channel MPMC（等效，无锁语义近似）；②无 UI 33ms/30fps 去抖聚合——事件按文件粒度直推，高频场景缺失节流；③规格 TaskEvent 枚举（Submitted/Started/Progress/Completed/Failed/Cancelled）无——替代为 log 事件桥（log_entry 20

### B11 DAG 引擎（9 项）

- **[BE-128]** partial — ①规格 NodeKind 7 类（Input/Operator/Output/Group/Mask/Parameter/Annotation）无——节点仅持 Box<dyn ImageOp>；②NodeState 状态机（Pending/Ready/Running/Completed/Failed/Disabled）无——以 dirty bool + cached Option 替代；③Graph
- **[BE-129]** partial — ①规格 TopoError::CycleDetected 附带环路径——实现 DagError::Cycle 无环路径（errors.rs:8）；②'100 节点 200 边 <1ms'无基准测试；其余核心（拓扑序/分层/环检测）真实且测试覆盖
- **[BE-130]** partial — 规格 7 规则（Acyclic/Connected/PortCompat/RequiredPort/DuplicateEdge/UniqueId/DimensionConsistency）未成体系：已覆盖 AcyclicCheck、UniqueId(部分)、RequiredPort 类存在性；缺 ConnectedCheck、DuplicateEdgeCheck（connect 允许重复边）、Po
- **[BE-131]** partial — ①无 execute_subgraph；②ExecutionContext 规格含 memory_budget+资源管理器——OpContext 无内存预算字段（context.rs:26-33 仅 pool/roi/cancel），'收集上游→实例化→执行→缓存输出'流程完整
- **[BE-133]** partial — 规格 on_failure(Abort/SkipAndContinue/AbortDependents)/parallel/lazy/max_concurrency 策略枚举完全未实现——parallel 有实际并行（等效规格 parallel 项），其余策略缺失；同层内单节点失败即中止（无 SkipAndContinue 选项）
- **[BE-134]** partial — ①DataType 8 种（Image/Mask/Number/Color/Point/Curve/Histogram/Metadata/Any）无；②EdgeKind 4 种（Data/Mask/Parameter/Control）无——仅边权 src_port/dst_port/sync_id；③Port 结构（required 等）无，仅有算子侧 PortMeta；④mask/paramet
- **[BE-135]** partial — 设计要求的 GraphMetadata(version SemVer/created_at/modified_at/app_version/custom)、GraphMigration trait、MigrationError 均未实现（rg 全库无命中）；format_version:u32 为唯一版本机制，加载后无独立 re-validate（依赖执行/validate 时验证）；创建/修改时
- **[BE-136]** missing — dag-engine.md:486-498 的 SubGraph{graph,exposed_inputs,exposed_outputs}、嵌套模板均未实现；同名概念 'Group' 被文件库分组占用，易混淆
- **[BE-138]** partial — 设计三项运行时检查缺两项：无图像尺寸兼容性检查（rg 'dimension' 无命中）、无 Any 端口类型擦除检查；端口校验在 build 时回退 0 仅告警(execution.rs:157-190)，严格校验只在连接期

### B12 持久化与状态（9 项）

- **[BE-140]** missing — state.md:48-186 的三层配置与 DetectedConfig{cpu_cores,total_memory,gpu_info,monitor_color_space} 未实现；system_info(system.rs:63-81) 仅内存(/proc/meminfo)+进程 RSS+缩略图缓存，无 CPU 核心数/GPU/显示器色彩空间；ConfigDefaults 分组域无；仅 
- **[BE-141]** partial — state.md:125-160 的 watch/ConfigEvent 未实现，事件改为命令层显式 emit AppEvent::SettingsChanged（等效但粒度粗）；settings 与图库/预设/批历史混存同一文件；平台配置目录约定未遵守
- **[BE-142]** degraded — state.md:229-294 的 SQLite 架构整体缺失；FileEntry 无 file_hash/collections/thumbnail_status 等字段；元数据(EXIF 等)按需从磁盘实时读(files_metadata)，不入库
- **[BE-143]** degraded — state.md:296-317 导入流程仅保留'路径去重'一环且为 canonical 路径去重而非'路径+哈希双重去重'；无 100 张<500ms 性能验证
- **[BE-144]** missing — state.md:319-355 的 FileFilter 多维筛选(标签/评分/收藏/集合/格式/日期/相机/有无 GPS+分页)与 FTS 搜索(10000条<50ms)全部未实现；文件量大时前端全量拉取 files_list 内存过滤
- **[BE-145]** missing — state.md:357-368 的 WatchedDirectory{recursive,auto_import} 未实现
- **[BE-146]** missing — state.md:404-428 的会话包设计整体未实现；保存/加载由 pipeline 命令+preset 机制等效替代但无快照导出/嵌入依赖能力
- **[BE-147]** partial — 5s 间隔+脏标记满足 SP3'至多 5s 状态丢失'（state.rs:126 注释确认 F32 修复）；设计 60s 默认未采用；崩溃恢复无提示 UI
- **[BE-148]** missing — state.md:463-473 的最近文件列表(settings.json 最多 20 条)未实现

### B13 GPS/元数据（9 项）

- **[BE-167]** missing — meta.md:166-196 的 MakerNoteRegistry 设计未实现；'未识别保存 Raw 字节'是唯一被保留的语义且未接入任何解析/序列化路径
- **[BE-168]** stub — meta.md:199-244 的 XMP 引擎整体未实现；read_xmp 甚至不做任何解析即返回，属占位恒值包装
- **[BE-169]** partial — meta.md:246-280 的 MetadataEdit 引擎未实现；元数据编辑入口仅 rating/tags 命令+JPEG 写回，无 keywords/copyright/GPS 编辑命令，无 sidecar 支持；'24MP<20ms'无基准
- **[BE-170]** partial — 设计要求 MetadataSerializer trait(serialize_exif/xmp+embed_jpeg/tiff/png)+sidecar；实际无该 trait、无 embed_into_tiff(standard.rs:251 注释说明 image crate 未暴露接口)、无 serialize_xmp(xmp.rs:4-8 read_xmp 仅透传 raw_xml 为 stu
- **[BE-171]** degraded — 设计要求 GpsCoordinates(lat/lon/altitude/时间戳/精度/landmark)+from_exif+to_dms_string+distance_to(Haversine)+bearing_to；实际全库无 GpsCoordinates/MapProjection 符号，read_gps 返回独立 GpsData(exif.rs:76-81 仅 lat/lon/alti
- **[BE-172]** partial — 设计要求 BuiltinGeoCoder 两级查找：本地 GeoNames 精简库(约 10 万条)→在线 Nominatim，LRU 缓存命中<1ms；实际无本地库、无 Nominatim、无 LRU 缓存(重复请求会重复出网)，无缓存命中性能证据；providers 为高德/百度/Google 而非设计指定的 Nominatim
- **[BE-173]** missing — 设计 docs/backend/meta.md:441-456 要求 MapProjection 瓦片/像素坐标与像素距离支撑地图视图；代码库无任何地图投影代码，前端亦无地图视图
- **[BE-174]** missing — 设计 docs/backend/meta.md:481-494 要求导出时隐私剥离；实际导出路径(pipeline.rs registry.write)无任何隐私过滤逻辑
- **[BE-175]** partial — 设计要求'记录警告继续解析最大化可恢复性'(ImageMetadata.warnings 字段)；实际 MetaDataBag 无 warnings 字段、无 ImageMetadata 统一容器，异常一律静默 None，不记录任何警告；无效 IFD 偏移/类型长度不匹配检测依赖 kamadak 内部行为，无自有校验层

### B14 色彩（8 项）

- **[BE-176]** partial — 设计要求 10 内置含 Adobe RGB/CIE XYZ/ACEScg 与 ColorSpaceDefinition 结构(primaries/white_point/transfer_function/rgb_to_xyz 矩阵)；实际缺 3 空间、无 ColorSpaceDefinition 结构(矩阵/白点信息散落在 builtin_icc 闭包 transform.rs:144-150)
- **[BE-177]** degraded — 设计要求 TransferFunction 枚举(sRGB 分段/Linear/Gamma PQ 1000/4000/10000/HLG/LStar/LUT)+eotf/oetf 对；实际无枚举无函数，PQ/HLG/LStar 全无，仅 lcms2 gamma 幂曲线近似
- **[BE-178]** partial — 设计要求自研阶段式管线(整数归一化→EOTF→XYZ→OETF→色域映射)+process_image 缓冲标签识别；实际为 lcms2 黑盒逐像素浮点循环，'标签匹配则跳过'以 from==to 短路近似；sRGB↔ProPhoto 10MP<5ms 无基准证据；逐像素循环为性能瓶颈
- **[BE-180]** stub — gamut.rs:4 注释自认 'Currently a no-op'；设计要求 GamutMapper 接口+5 策略(Clip/SLL/HPMinDe/LCLIP/Adaptive)+扇形采样+LUT 缓存+AdaptiveMapper 10MP<20ms 全部缺失；实际色域映射完全依赖 lcms2 intent 内部处理
- **[BE-181]** partial — 设计要求 IccProfile 解析(header/tag_table/description/copyright)→to_cs_definition→create_transform+IccManager 动态构建 Custom 转换；实际 IccProfile 是字节透传(icc.rs:5-12 评估注释),无 IccManager、无 to_cs_definition；加载+解析<10ms 
- **[BE-182]** partial — 设计要求 L1 最近 16 个 ColorTransform LRU(复合键)+L2 ICC Arc 共享+OnceCell 防击穿+命中率>90%；实际仅 OnceLock 内置 ICC 字节缓存(每请求 lcms2 重新构造 Profile 与 Transform)，无 L1、无命中率统计；lru crate 仅在 imgcore-thumb/cache.rs 与 imgcore-dag/ca
- **[BE-183]** missing — 设计要求像素数>100,000 自动分块 rayon 并行(每线程本地缓冲)；实际逐像素串行且无分块逻辑；rayon 依赖存在于 workspace/dag/tasks Cargo.toml 但 imgcore-color 未使用
- **[BE-184]** missing — 设计要求 ViewingConditions(适应场亮度/背景/周围环境/D 因子)下 XYZ→感知属性；全部缺失，HDR 宽色域管线无色彩外观支持

### B15 缓冲/Schema/日志/事件（16 项）

- **[BE-062]** partial — 审计 F08 类似问题的残留变体：ThumbnailReady 是零发射点变体——缩略图完成从不通知前端，前端 onThumbnailReady/thumbnailEntries 永远不会收到真实数据；命令 docs 事件表声明存在
- **[BE-063]** partial — log_error 后端从不发射——错误信息只经 log_entry 桥（level error）+ invoke 错误码传递；前端消费分支形同虚设；若设计意图为后端主动错误事件需补发射点
- **[BE-064]** partial — state_kind 恒为 'library'（main.rs:158-161），规格要求 batch/library/pipeline 三类通知——管线/批次变化同样触发该事件但载荷不区分来源，前端仅用于刷新文件列表；batch/pipeline 变化无针对性 state_kind
- **[BE-185]** degraded — 设计要求 PixelFormat 14 变体(U8x1-4/U16x1/3/4/F16x3/4/F32x1/3/4/U8BGR/U8BGRA/U32)与最大维度 65536；实际仅 channels 1/3/4 的 f32 存储(无 pixel_format 字段、无位深/格式变体、无 65536 上限校验仅 image.rs:82 零尺寸校验)，BGR/BGRA/U8/U16 全无；layout
- **[BE-186]** partial — 设计要求 MemoryLayout(Dense/Planar/Custom)+BufferData(Owned/Borrowed/BorrowedMut 零拷贝包装解码器输出与 mmap/DeviceMemory 预留 GPU)；实际无类型，解码器输出必经 f32 转换(非零拷贝包装)，无 mmap/GPU 预留
- **[BE-188]** missing — 设计要求同尺寸缓冲区 acquire/release 复用(1080p 预览帧)+reuse/allocation 复用率>95%；实际无内存池，预览管线每帧新分配，image.rs 分配路径无池化
- **[BE-189]** partial — 设计要求 convert_format/fill_rect/行复制/伽马组合/逐像素 SIMD(SSE2/AVX2/AVX-512/NEON/SVE 约 4-10x)；实际仅 3 个算子的 SSE2 且注释自述加速 1.4-1.7x(exposure.rs:10)，无 AVX2/AVX-512/NEON/SVE；设计所列 convert_format/fill_rect 不存在故无 SIMD 版
- **[BE-190]** partial — 设计要求调试构建边界检查+0xDC 死填/0xFD 释放填；实际无任何毒值填充(全库搜索零命中)；sub_region/blit_from/fill_rect/convert_format/resize 均无实现，仅部分几何操作在 ops 层满足不可变语义
- **[BE-191]** partial — 种类与设计完全不同(设计为 Slider/Dial/NumberInput/Checkbox/Switch/Select/RadioGroup/ColorPicker/ColorWheel/CurveEditor/PointSelector/HistogramView/Group/Button)；无 Widget 结构即 constraints(range/step/options/pattern
- **[BE-192]** partial — 设计要求 Widget.to_json_schema 按控件类型推导( numeric/enum/boolean/array/object)与 camelCase 序列化、反序列化兼容短名/imgcore:schema/* 全名；实际仅 schemars 通用生成+静态 JSON，无按控件推导、无 camelCase 约定(参数键为 snake_case 如 from/to)、无全名兼容层
- **[BE-193]** partial — 设计要求 Widget.validate 返回类型化 ValidationError(Required/OutOfRange/PatternMismatch/InvalidOption)；实际返回 SchemaError::Validate 拼接字符串(validate.rs:42-44)，前端无法按错误类型分支处理；required/range/enum 能力经 JSON Schema draf
- **[BE-194]** partial — 设计要求 trait 含 kind_name/default_label/to_json_schema/validate/render 并经 WidgetRegistry.register_custom 注册供插件使用；实际 trait 仅 kind/render 两个方法、无 registry 类型(全库搜索零命中)、imgcore-plugin 无调用点，WidgetContext/Widge
- **[BE-195]** missing — 设计要求 label 支持 __tr: i18n key(fallback 末段)+VisibilityRule 条件可见性(Equals/NotEquals/GreaterThan/LessThan/In/Expression)；实际前端 label 硬编码英文文案(如 PreviewView.tsx 'Zoom in')，无任何 i18n 或条件可见性机制
- **[BE-196]** missing — 设计要求 Value: Null/Bool/I64/F64/String/Vec/Map/Color[4]/Point[2]/Curve(ControlPoint 含贝塞尔切线/Step/Linear)；实际无 Value 类型系统，曲线/颜色参数以 JSON 数组透传，无类型约束
- **[BE-203]** partial — 差异：fmt 终端 layer 默认写 stdout 而非设计要求的 stderr(logging.rs:46-51 无 .with_writer 指定)；内存缓冲 512 条而非设计 1000 条(LogBuffer::new(512) logging.rs:28)；EnvFilter 默认 imgcore=info,warn(logging.rs:30) 非 debug 级；文件为 JSON 
- **[GD-123]** missing — 设计要求的批处理日志 JSON 持久化与 Clear Logs 按钮均缺失；仅批历史 BatchRecord(含逐项状态)持久化于 imgcore-state.json

### B16 命令层残余（9 项）

- **[BE-067]** partial — 文档称 26 个在用码，实际在用文档码 23 个：generate_error、not_implemented 无任何使用（system.geocode 已改 geocode_failed，system.rs:124 注释 F09）；另有未入文档的在用码 internal_error×11、cancelled×4、geocode_failed、pipeline_busy、invalid_port、
- **[BE-245]** partial — 验收要求 StatusBar 显示『脏状态』，实际脏指示（isDirty 来自 useAppStore，由 saveGraph markClean 熄灭）渲染在 PipelineToolbar 而非 StatusBar——功能存在但组件位置与清单不符
- **[BE-251]** partial — 清单要求『标签过滤与搜索』，实现为文件名搜索+文件类型（image/raw）过滤——无 tag（标签）过滤，ImageCard 虽有 tag 显示但 FilterBar 不按 tag 过滤
- **[BE-254]** partial — 验收要求『分类列表渲染（依赖 operators_list/categories）』——operators_categories 后端真实实现（按 7 类聚合 count）且前端已加载，但 PluginBrowser 不渲染分类：无分类侧栏/分组头，只有扁平列表。categoryDefs 全仓零 UI 引用（rg 验证）
- **[BE-263]** partial — 清单要求『算子名称与参数摘要』——节点只显示名称+op_id 类型，**不显示参数摘要**；设计文档 2026-07-26-dag-editor-design.md §3.3 亦未含参数摘要元素，实现与设计文档一致但与清单措辞不符
- **[BE-269]** partial — 验收对应命令 pipeline_remove_node 未在删除链路中被调用（rg 验证 pipelineApi.removeNode 零调用）；删除仅本地生效 + 依赖显式保存同步后端——命令级删除链路缺失，重启后未保存的删除可能恢复
- **[BE-272]** partial — 清单要求 ContextBar 提供插件浏览器切换按钮——组件具备能力但真实宿主（DevelopView）不传 prop，按钮不渲染；因浏览器常驻左栏，功能上等效可用，但与清单交互不符
- **[GD-004]** partial — ①左面板无标题栏折叠按钮（仅快捷键）；②折叠态为 12px 窄条+≡图标，非设计'仅显示标题'窄条，也无▲/▼ 按钮形态；③Ctrl+B 仅折叠 Filmstrip、Ctrl+\ 折叠右面板——设计'Ctrl+B 一键折叠/展开所有面板'未实现
- **[GD-008]** partial — ①窗口控制按钮（最小化/最大化/关闭）缺失——设计中 [—][□][×] 未实现（依赖 Tauri 系统边框或快捷键）；②'插件状态指示器'实为后端连接状态指示器（backendIndicator 显示 Connected/Disconnected，TitleBar.tsx:166-175），插件加载状态无指示（useAppStore 无 pluginStatus）

### F1 覆盖系统四级（28 项）

- **[UI-703]** degraded — docs/frontend/override.md 设计的 4 级覆盖层级（Template/Group/Image/Manual）未实现；useOverrideStore 为 (nodeId, imageId) 两层模型，无层级与计数。
- **[UI-708]** missing — 设计 3.5 节三种 badge（inherited 灰 / values vary 黄 / override 黄）均未实现；'values vary' 概念整体缺失。
- **[UI-709]** degraded — 功能可用但结构简化：无 90px 右对齐标签、无 inherited 空心圆/expression 紫点（getOverrideMode 只返回 inherited/override，ControlPanel.tsx:81-85）。
- **[UI-711]** missing — 多选（框选/多节点）整体未实现，UI-708 的 values vary 亦由此缺失。
- **[UI-713]** missing — 紫色主题表达式编辑器、实时预览值均无；后端也无表达式求值命令。
- **[UI-901]** degraded — 设计 override.md:9-16 的四级模型只实现 Image 一层；无 activeLevel 状态、无 level 维度覆盖键
- **[UI-902]** degraded — 设计 override.md:42-47 的四级优先级/继承链算法 (override.md:193-260) 未实现
- **[UI-903]** degraded — 设计 override.md:66-83 的三态视觉规格未实现；--clr-override-inherit/expression 变量无定义
- **[UI-904]** missing — 设计 override.md:83 'Inherited from Group/Overridden at Manual level/Expression: ...' 悬停提示缺失
- **[UI-905]** missing — 设计 override.md:153-182 覆盖菜单（Set Value Here/Reset/Edit Expression/继承链值）整体缺失
- **[UI-906]** partial — 设计 override.md:162 'Set Value Here' 菜单项缺失，但当前层级（image）设固定值的能力通过直接编辑可达
- **[UI-907]** partial — 设计 override.md:163 的逐参数 'Reset to Inherited' 菜单缺失；Reset 按钮为节点级全清，且需手动点 Apply 退出覆盖模式 (ParameterPanel.tsx:75-78)
- **[UI-908]** missing — 设计 override.md:298-345 表达式编辑器/求值器未实现；ParamRow.tsx:203-209 的 expression 分支为不可达死代码
- **[UI-909]** missing — 设计 override.md:166-171 继承链只读值+当前层级高亮未实现
- **[UI-910]** partial — 设计 override.md:135 '显示值但只读/灰色' 未实现——交互改为直接编辑创建覆盖（审计 F03 有意的产品决策，等效可用但无灰色视觉反馈）
- **[UI-912]** missing — 设计 override.md:137 的表达式模式（输入框替代 Widget）未实现；ParamRow 中仅残留提示渲染
- **[UI-913]** missing — 设计 override.md:285-345 全部未实现；无任何 Function 构造器求值代码
- **[UI-914]** missing — 设计 override.md:558 表达式错误提示未实现
- **[UI-915]** missing — 设计 override.md:357-362 的一致性三态未实现
- **[UI-916]** missing — 设计 override.md:386-393 批量设置流程未实现
- **[UI-917]** missing — 设计 override.md:368 onBatchReset 未实现
- **[UI-918]** missing — 设计 override.md:405-410 键盘交互表未实现（无层级可切，与 UI-901 一致）
- **[UI-919]** missing — 设计 override.md:408 未实现
- **[UI-920]** missing — 设计 override.md:409 未实现
- **[UI-921]** missing — 设计 override.md:410 未实现
- **[UI-922]** missing — 设计 override.md:547 未实现
- **[UI-923]** missing — 设计 override.md:557 'Preset override conflicts with existing overrides' 对话框未实现
- **[UI-924]** missing — 设计 override.md:419-434 三处存储（运行时/Preset JSON/后端持久化）仅运行时一处存在；设计文件后端持久化（每图覆盖记录）也不存在

### F2 DAG 编辑（52 项）

- **[GD-051]** degraded — '四尺寸独立淘汰'未实现——单一 LRU 共享字节预算逐出（cache.rs:60-65），非每尺寸独立淘汰；'应用关闭后清空'仅对内存缓存成立（进程退出自然释放），磁盘 thumb_cache 目录（files.rs:303）不清理
- **[GD-053]** partial — 缺文档承诺的'破损图标覆盖层'与'点击重试按钮'（faq.md:136 描述）；实现为 Skeleton 占位 + 定时自动重试（连续失败达 MAX_THUMBNAIL_AUTO_RETRIES 后停止），等效降级但交互入口不同
- **[GD-054]** partial — 拓扑顺序、层内并行、图内缓存真实成立；但'参数变化仅本节点及下游级联失效'的跨执行缓存不成立——每次渲染都从 PersistedGraph 重建全新 Graph 全量执行（execution.rs:68），缓存/级联失效仅存在于 imgcore-dag 库层（scheduler.set_param），tui 交互路径未使用
- **[GD-055]** partial — 滚轮缩放（Ctrl+滚轮同效，ReactFlow 默认 zoomActivationKeyCode）、0.1-4 倍、点状网格、节点拖边缘自动滚动（ReactFlow 内置）成立；'中键拖拽平移'未配置（默认左键拖空白平移等效）、'Shift+滚轮水平滚动'未配置（Shift 被 ReactFlow 用作框选键）
- **[GD-056]** partial — MiniMap 显示与点击/拖拽定位（ReactFlow 内置）成立；'可开关'未实现——无开关 UI 也无 settings 项，常驻显示
- **[GD-057]** partial — 缺节点标题区启用开关（开关仅在 ParameterPanel PluginHeader.tsx:34-50）、缺参数摘要区；StatusDot 在右下角（文档右上角），状态集为 idle/computing/done/error（文档 idle/dirty/computing/ok/error，无 dirty/ok 命名）；禁用心显示 opacity 0.4（DagNode.tsx:33,101）
- **[GD-060]** missing — 完全缺失；唯一接近的是 PluginBrowser 单击选中（PluginCard.tsx:70），无法在画布添加节点
- **[GD-061]** partial — 拖出/释放连线成立；'悬停端口放大 1.5 倍'、'端口名 tooltip'、'有效目标端口高亮蓝色'均未实现（DagNode.tsx Handle 为静态样式，无 hover 规则）
- **[GD-062]** partial — 无环 ✓、禁止自连接 ✓（自环被环检测拒绝）、类型兼容 ✓（无类型字段，图像端口互兼容；validate_edge_ports 仅校验端口名存在性）；'端口唯一（占用端口连接替换原连接）'未实现——duplicate_edge 只拒绝 src+dst+port 完全相同的重复边（pipeline.rs:529-536），同目标端口连第二条边不会被替换而是叠加
- **[GD-063]** missing — 完全缺失（拖拽过程中无前端校验与视觉反馈，错误只在提交后出现）
- **[GD-064]** partial — Delete 删除成立；'重连'依赖 ReactFlow 默认 edgesReconnectable + remove/connect 事件组合，无显式 onReconnect 处理（拖一端到新端口会先 remove 旧边再 onConnect，产生两次 undo 记录）；'变蓝高亮选中'仅为不透明度变化（正常态已是半透明蓝）
- **[GD-065]** partial — 计算中流动动画 ✓；'正常灰色'未实现（正常为半透明蓝）；'选中蓝色 2px'未实现（选中仅 opacity 1，无 2px 加粗）；'无效连接目标端口变红'未实现（同 GD-063）
- **[GD-066]** partial — 'Shift+单击范围选择'未实现（ReactFlow 的 Shift 为框选键，范围选择仅存在于图库 ImageCard selectRange）；多选时 ParameterPanel 显示空状态'Select a node...'（ParameterPanel.tsx:108-110），无文档承诺的 'N nodes selected'
- **[GD-068]** partial — 重复（偏移 100,100 同参数）完整 ✓；复制仅存 clipboard 无粘贴消费方（clipboard 在 store 中无任何读取点），Ctrl+C 键未绑定（仅有 title 提示），'复制到剪贴板'半成品
- **[GD-069]** partial — Delete 键/工具栏删除+连带删边+可撤销 ✓；'右键删除'未实现（DagNode 无 onContextMenu）
- **[GD-071]** partial — 50 步上限与 develop.md 一致（pipeline-editing.md '深度不限'与此矛盾）；'导入'不可撤销（loadGraph/loadPipeline 无 pushUndo，306-373）；'不同照片历史独立'不成立——管线为全局 active_pipeline、undo 栈单一份，切换照片不重置
- **[GD-073]** missing — 完全缺失（拓扑分层 topo_layers 存在于 imgcore-dag/topology.rs，但无前端布局算法接线）
- **[GD-074]** missing — 完全缺失；preset 保存/加载走 prompt 输入名称/ID（PipelineToolbar.tsx:85-103），与 JSON 模板文件导出/导入语义不同
- **[GD-078]** partial — 后端数据完整但前端画布底部无 PipelineStatus 栏——DevelopView.tsx/PipelineEditor 均无节点数/边数/执行时间显示，功能整体缺失于 UI 层
- **[GD-080]** missing — 该规格仅存在于文档故障排除节。前端无任何‘参数输入聚焦时禁止节点拖拽’逻辑——ReactFlow 节点在参数输入框聚焦时仍可拖拽；点击画布空白取消焦点也无实现
- **[GD-082]** degraded — 规格列 14 种 Widget，实际仅 6 种：Color 经 F04 审计后回退 TextWidget（ParamRow.tsx:184-191、usePluginStore.ts:186 注释），Point/Size/Path/Lensfun/Rectangle/Brush/MaskHls 全部无实现
- **[GD-083]** partial — 实现为单级 50ms 尾部防抖（最后一次变更后 50ms 提交），无‘拖动中 50ms 同步+停止后 300ms 终刷’两级策略；设置项 smart_debounce_ms（SettingsDialog.tsx:173-183 滑块 0-1000ms）仅写 settings，未被 usePipelineStore 硬编码的 50ms 消费——设置不生效
- **[GD-084]** degraded — 滑块/曲线/颜色 50+300ms、数字/路径即时、下拉/开关 100ms 的分控件防抖差异全部未实现：NumberWidget 每次击键 onChange（NumberWidget.tsx:65）仍被 50ms 防抖合并；Enum/Bool 同样 50ms
- **[GD-085]** partial — 双击滑块复位：SliderWidget.tsx:49-72 无 onDoubleClick；右键 Reset：ParamRow.tsx 无 onContextMenu；OverrideDot.tsx:28-38 为静态 span 无 onClick。仅覆盖模式的 Reset/Apply 按钮（ParameterPanel.tsx:155-174）真实可用
- **[GD-086]** missing — 全库 onContextMenu 仅存在于 ImageCard.tsx:218 与 GroupChips.tsx:101（非参数行）；参数行右键菜单（复位/复制/粘贴）不存在
- **[GD-089]** partial — Shift+精细调节、双击复位未实现（无 onDoubleClick/onKeyDown）
- **[UI-502]** partial — 设计要求 canUndo=false 时按钮禁用，但 store 未暴露 canUndo/canRedo，按钮恒可点（空栈时点击无效）；未入栈的 setNodeParams 调用需配合 updateNodeParams 才能撤销（:482-484 注释）
- **[UI-503]** partial — 同 UI-502：canRedo 未暴露，按钮恒可点；pushUndo 时清空 redoStack（:249），redo 仅在 undo 后可用
- **[UI-504]** partial — deleteKeyCode='Delete' 覆盖了 xyflow 默认 ['Backspace','Delete']，Backspace 键删除不生效（全库无 Backspace 绑定）；设计要求 Delete/Backspace 双键
- **[UI-505]** partial — 前端 handleValidate 忽略返回的 ValidationResult——失败时按钮不变红、无 issues 展示；仅有全局 pipelineState==='error' 时工具栏右侧显示 'Error' 文本（PipelineToolbar.tsx:183），与'按钮变红'规格不符
- **[UI-506]** missing — 设计规格 dagre LR 布局（nodesep 50/ranksep 100）无任何代码；快捷键仅打警告日志
- **[UI-508]** missing — 'Zoom: 120%' 显示完全缺失；对比 PreviewView.tsx:342 有实现（Math.round(zoom*100)%），DAG 工具栏未做同样接线
- **[UI-511]** partial — 设计要求 panOnDrag=[1,2]（中键/右键），实现为默认 true（左/中键）——右键平移缺失，左键平移额外可用；且左键拖拽占位导致无框选（见 UI-512）
- **[UI-512]** partial — 设计'拖拽框选多节点'未实现；仅 Ctrl+单击多选 + Ctrl+A 全选（App.tsx:143-150 → PipelineEditor.tsx:149-155）
- **[UI-515]** degraded — 三态视觉实现存在但永不可达——所有节点恒显示灰色 idle 点；仅边的 computing 动画（全局 pipelineState==='computing'，PipelineEditor.tsx:100-111）真实驱动
- **[UI-518]** partial — 缺悬停放大/tooltip/not-allowed 光标；非法连接失败仅后端报错 toast，前端无红色光标提示
- **[UI-520]** partial — 端口拖出连线创建链路真实可用，但规格的视觉细节未实现：未设置 connectionLineStyle（无 #4a9eff 品牌蓝预览线，走 ReactFlow 默认灰连线）；DagEdge.tsx:34-38 BaseEdge 无 markerEnd、PipelineEditor.tsx:294 defaultEdgeOptions 仅 type——arrowclosed 箭头标记缺失
- **[UI-522]** missing — Rename/Copy/Duplicate/Validate/Disable/Delete 右键菜单在 DAG Editor 中无任何实现；其中部分能力（Delete/Validate/Duplicate）分散在工具栏与快捷键，Rename/Disable 无菜单入口
- **[UI-523]** missing — store action 与后端命令完备，但无任何 UI 入口（无右键菜单、无双击重命名、无内联编辑），功能不可达
- **[UI-524]** partial — Copy 复制内容仅存入 s.clipboard（usePipelineStore.ts:408），全库无任何粘贴（paste）消费点；右键菜单 Copy 项缺失。Ctrl+D 实际执行的是 duplicate 语义而非 copy+粘贴
- **[UI-525]** partial — 复制粘贴能力真实（后端落库），但规格入口'右键菜单 Duplicate'缺失——功能经工具栏/快捷键可达，判定 partial
- **[UI-526]** partial — 启用开关在 ParameterPanel 头部而非'节点头部 BoolWidget'；DagNode 无内嵌开关；右键菜单 Disable 缺失。设计要求'禁用后触发管线重算'——toggleNode 仅 markDirty（置 Unsaved 指示），不触发 previewApi.request，无自动重算
- **[UI-527]** missing — 设计'Drag plugins here'+虚线边框引导完全缺失
- **[UI-529]** missing — 完全缺失
- **[UI-532]** missing — 完全缺失
- **[UI-533]** partial — 规格为'保存管线到预设'，实现为保存当前活动管线；保存为预设需手动点 Preset 按钮+prompt 输入名称
- **[UI-534]** stub — 快捷键本身是显式 TODO 占位；加载预设无选择列表 UI，仅 prompt 输入预设 ID
- **[UI-535]** missing — 完全缺失
- **[UI-536]** missing — '3 nodes, 2 edges | Exec: 45ms' 底部状态条缺失；执行耗时也未在 UI 任何位置展示
- **[UI-538]** missing — 参数修改后仅工具栏 ● Unsaved 管线级指示（PipelineToolbar.tsx:184-192），节点级 dirty 黄框缺失
- **[UI-539]** partial — 红框、悬停错误 tooltip 均缺失；且 node.state 从未被后端数据填充，错误状态点实际不可达
- **[UI-540]** partial — 多选时 store 仅存单值 selectedNodeId，面板直接渲染第一个选中节点——'多选清空面板显示占位'未实现（ReactFlow 框选/多选只是视觉选中）

### F3 控件库（26 项）

- **[UI-801]** partial — 防抖在 store 层对全部控件统一 50ms（等效满足）；轨道 4px/thumb 16px 品牌蓝带白边为 Fluent 默认样式，未按规格自定义。
- **[UI-803]** missing — 精细模式（step×0.1）未实现。
- **[UI-804]** missing — 双击重置 defaultValue 未实现。
- **[UI-805]** missing — 滚轮逐 step 增减未实现。
- **[UI-806]** missing — 两档提交模式未实现；当前所有参数变更恒定 50ms 防抖。
- **[UI-807]** partial — 提交时机为实时而非 Enter/失焦确认——行为差异但值链路可用；无受控编辑态（编辑中值会被 store 回写打断，大数值逐位输入受限）。
- **[UI-808]** missing — 长按加速未实现。
- **[UI-809]** missing — Esc 取消恢复原值未实现。
- **[UI-810]** partial — 非数字不提交满足；越界钳制而非拒绝、无红边框，与规格不符。
- **[UI-811]** degraded — 输入文字过滤选项未实现（原生 select 无此能力）；键盘行为依赖浏览器原生。
- **[UI-813]** missing — 系统文件选择器（dialog.open）、拖放填充、无效红色均无；input.source/output.destination 类参数仅能手输文本。
- **[UI-814]** missing — 色相条/SV 面/Hex 输入均无；此为实现层主动移除（审计 F04 记录）。
- **[UI-815]** missing — X/Y 与 W/H 双等宽 NumberWidget 并排未实现。
- **[UI-816]** partial — 拖拽中 X 可越过相邻点（注释说明为审计 F04 有意为之：拖拽不重排、结束排序），与规格'X 不能越过相邻点'不符但最终数据有序；点命中容差 0.05 偏大。
- **[UI-817]** missing — 右键删除控制点未实现；控制点只能靠拖出/重置。
- **[UI-818]** missing — 双击恢复线性对角线未实现（内部 DEFAULT_CURVE 存在但无恢复入口）。
- **[UI-819]** missing — 通道切换未实现；通道分离仅能通过面板内三个独立 curve 参数行间接实现。
- **[UI-820]** missing — 设计 widgets.md:530 '直方图叠加可选显示' 完全未实现；前端无任何 CurveWidget 直方图代码
- **[UI-821]** missing — 设计 widgets.md:534-540 五种预设曲线（含控制点数值）均未实现；DEFAULT_CURVE (CurveWidget.tsx:33-39) 仅对角线
- **[UI-822]** missing — 设计 widgets.md:88,546-554 的 mask_hls 控件完全缺失
- **[UI-823]** missing — 设计 widgets.md:89,556-564 的 lensfun 控件（型号搜索下拉/畸变色差暗角滑块/自动检测）全部缺失
- **[UI-824]** missing — 设计 widgets.md:90,566-573 的 rectangle 控件（比例锁/画布拖拽覆盖）缺失；crop 参数退化为普通数值输入
- **[UI-825]** missing — 设计 widgets.md:91,575-584 的 brush 控件（大小/硬度/流量/密度/叠加模式/画布光标）全部缺失
- **[UI-827]** missing — 设计 widgets.md:93 'widget: custom 触发 CustomWidget' 无任何实现痕迹
- **[UI-828]** partial — 规格的'widget 字段精确匹配、按 group_title 分组、order 排序'三要素未实现：后端 group 恒为 'General'（mod_utils.rs:144），前端也无 group_title/order 字段；类型+min/max+enum 推断路径真实可用
- **[UI-829]** degraded — 设计 widgets.md:592-609 的分类型防抖表（Slider 50/Number 100/Curve 50/Path 0/其余 300+与用户设置取 max）未实现；固定 50ms 对全部控件生效，用户设置项是假接线（写后端但永不读取）

### F4 预览+参数面板（28 项）

- **[GD-090]** missing — 规格‘参数面板底部辅助视图（曲线/HSL/直方图）’无任何实现；曲线编辑仅在 CurveWidget 行内
- **[GD-091]** partial — 加载中为居中 spinner+文字而非‘左上角 StatusDot spin+Processing...’；失败态仅 'Preview failed' 文字，规格要求的重试按钮缺失
- **[GD-092]** partial — 规格的 Fill、100%/1:1（快捷键 Z）、33%/50%/66% 预设按钮均未实现；F 快捷键未接线；仅有连续缩放滑块（10-400%）可达成 100%
- **[GD-093]** partial — 滚轮缩放（含光标锚定）真实可用但不区分是否 Ctrl；Ctrl+0 重置的 imgcore:fit-to-window 事件被 PipelineEditor.tsx:162-171 消费为画布 fitView，与预览缩放无关；无精确百分比输入框
- **[GD-094]** partial — 1.25 倍步进与 10%-400% 范围符合规格；‘双击 Fit 恢复适应窗口’未实现（Fit 按钮无 onDoubleClick）
- **[GD-096]** partial — 规格四类平移仅实现中键拖拽：左键拖拽未实现（e.button!==1 直接 return）、Shift+滚轮水平平移未实现、工具栏复位按钮未实现
- **[GD-097]** missing — 切换图像时 zoom/pan/fitMode 状态全部保留，不回到图像中央，也不与缩放级别联动复位
- **[GD-099]** degraded — 规格 Off/Left-Right/Top-Bottom/Swipe 四种模式仅实现 Off↔Left-Right 两种；Top-Bottom 上下并排、Swipe 滑动分割（拖拽分割线）无实现
- **[GD-102]** missing — 三分/对角线/黄金比例叠加全无；SettingsDialog.tsx:259 'Show grid' 仅控制 DAG 画布背景点阵（PipelineEditor.tsx:301-303），与预览叠加无关
- **[GD-103]** missing — crop 节点仅参数面板可调（07-results.spec.ts:60-83 验证 width/height 持久化），画布叠加层整体缺失
- **[GD-104]** missing — 预览角落直方图叠加（四角可选、半透明背景）不存在；HistogramView.tsx:23 为图库信息面板的全尺寸直方图，非预览叠加
- **[GD-105]** missing — 分辨率、文件大小、迷你直方图全无；位深显示为 `{bit_depth}-bit`（非恒 32-bit float），色彩空间仅在有元数据时显示
- **[GD-106]** missing — InfoBar 本身缺失故迷你直方图无从谈起；点击展开完整直方图亦无实现
- **[GD-107]** partial — 全屏仅含图像画布符合‘仅显示图像’；但 F11 快捷键未显式处理、顶部滑入半透明工具栏（退出/缩放预设 F/Z/对比/上一张下一张）整体缺失；←/→ 依赖鼠标悬停画布而非全屏态
- **[GD-109]** missing — DPR>1 时 100% 缩放是一个 CSS 像素对应一个图像像素（非物理像素）；全库 devicePixelRatio 仅 CurveWidget.tsx:124（曲线 canvas）使用
- **[GD-110]** partial — DagNode 的 node.state 字段在 toPipelineNode(usePipelineStore.ts:121-140) 中从不填充——红色错误标记实际永不显示；‘按钮操作 100ms 防抖验证’无对应实现；toolbar 状态与 50ms 防抖为可观测面
- **[GD-111]** missing — ‘每次切换照片自动适配 Fit’未实现；与 GD-097 同根（无 activeFileId 状态复位 effect）
- **[UI-601]** partial — 一体化单行存在，但缺 PREVIEW 标题段、缺文件信息段；对比为单个图标按钮而非 [Original][After] 按钮组——设计三段式结构只实现了一半
- **[UI-602]** missing — 文件名|分辨率|规格|EXIF 摘要未在预览顶部栏展示（Library 信息面板有等价内容但位置不同）
- **[UI-603]** degraded — 按钮步进 25% 而非规格 ~10%（e2e 断言 125% 固化该行为）；另有 Slider 提供连续缩放补偿
- **[UI-605]** degraded — 设计明确'按钮组切换（非拖拽分割）'显示其一，实现为单图标按钮切换分割视图同时显示两图——交互与规格不同；激活态为 primary appearance 非'品牌蓝背景白字'按钮组
- **[UI-607]** partial — 20px 方格棋盘背景未实现；图像自适应居中存在但无 0 2px 12px 阴影与圆角
- **[UI-609]** partial — 规格'仅缩放>100% 时可平移'的守卫未实现——任意缩放级别（含 fit/100% 以下）都可中键拖拽
- **[UI-611]** partial — 规格'脉冲动画'实现为 spinner，且切换图像时（selectFile→clearPreview，useAppStore.ts:193-206）previewState 走 idle 分支渲染空白——'切换图像'场景无任何加载指示，仅管线执行中显示
- **[UI-612]** partial — 文案为 'Preview failed' 而非 'Failed to load'；重试按钮缺失；且 error 态仅由 pipelineState==='error' 驱动，图像加载失败（img onerror）不进入该态
- **[UI-702]** missing — 设计 3.2 节 PanelHeader 完全未实现。
- **[UI-704]** degraded — category 传的是节点启用态而非算子类别（ParameterPanel.tsx:131）；icon 与 tags 无对应代码。
- **[UI-705]** missing — 插槽存在但无数据源接线，等效缺失。

### F5 图库/元数据（30 项）

- **[GD-012]** partial — StatusBar.tsx:52-54 ramText 为固定色 neutralFg2，无 80%→黄、95%→红的阈值变色逻辑；used_mb 已由后端提供但前端未用于占比计算
- **[GD-013]** partial — 后端 files_list 返回的 imgcore_state::FileEntry（library.rs:9-20）不含 image_info 字段，StatusBar 的 colorSpace/bitDepth 恒为 null → 恒显 '—'（stub 数据源）；规格 '32-bit float' 位深未实现；批处理运行时无迷你进度条，仅 'N queued' 文本；色彩空间/位深仅 dev
- **[GD-014]** partial — Ctrl+O 快捷键为 TODO stub（App.tsx:162-164 仅 console.warn），Ctrl+I 未注册——规格要求 Ctrl+I/Ctrl+O 均可导入；openDialog 返回的 ids 未被使用（未选中新文件）
- **[GD-015]** missing — 拖放导入完全未实现——file-management.md 的拖放导入章节与 EmptyState 'drag files here' 文案均无对应代码
- **[GD-016]** partial — 后端无任何 thumbnail_ready 事件发射点（crates 全仓搜索无命中），App.tsx:78-80 与 events.ts:41 的事件监听为死代码——设计的事件驱动替换被 files_thumbnails invoke 返回替代，功能等效但事件链路缺失
- **[GD-019]** partial — '自动选中新文件'与'库中无文件时自动选择第一张并在预览区打开'两个环节缺失——openDialog 返回值（新增 id）被丢弃；仅缩略图生成与分组树更新成立
- **[GD-020]** partial — '空白处单击取消全部选中'未实现——ImageList 容器与画廊无空白点击处理；ctrl+click 重复点击取消选中已实现（useAppStore.ts:164-169）
- **[GD-021]** partial — Ctrl+Click（multi 分支）同样强制 mode:'develop'（useAppStore.ts:176），与规格'仅想浏览需用 Ctrl+Click'（不切换模式）冲突
- **[GD-022]** partial — 规格'计数点击可清除选中'未实现（count span 无 onClick）；无'滑入'动画；批量评星/移除按钮（file-management.md:183-185）也未实现
- **[GD-026]** partial — 清除按钮（×）未实现——规格 library.md:73 要求带清除按钮；实现采用 300ms 防抖（与 library.md 一致、与 file-management.md '无防抖' 表述冲突，文档自相矛盾，实现选 300ms）
- **[GD-031]** degraded — 规格（library.md:86）为'按当前选中的排序字段立即执行一次升序排列'，实现为同字段升/降序切换（F03 有意注释'不再恒重置为升序'）——行为降级：无法从任意方向一键回到升序
- **[GD-033]** partial — 三个入口缺一：无 GroupTree 组件（file-management.md:267 规格），'GroupTree 空白处右键 New Group' 不可用；输入交互用 window.prompt() 而非规格'内联输入框 Enter 确认 Esc 取消'
- **[GD-035]** partial — ImageCard 右键菜单无 'Remove from Group' 项（ImageCard.tsx:165-207 仅 Remove from Library/Add to Group/Set Rating）——file-management.md:303 规格的分组视图右键移出功能缺失，后端链路空置
- **[GD-036]** missing — file-management.md:305-311 的 EXIF 拍摄日期自动分组（含 mtime 兜底、默认启用、设置开关）完全未实现
- **[GD-040]** partial — interface.md:310 要求的'批量评星'完全未实现——MultiSelectBar 仅 Group/Batch 两按钮（:39-61），无评星控件；后端也无批量评星命令（files_set_rating 单文件）
- **[GD-041]** partial — 亮度直方图缺失——后端 compute_histogram 返回 luminance（files.rs:433-489）但前端 drawHistogram 只画 r/g/b 三通道（HistogramView.tsx:72-76），luminance 被丢弃；预览图用 asset 协议替代规格的 tauri://localhost/image/{id}（后端无该协议，等效可用）
- **[GD-044]** partial — 规格要求 'Drop images here to import' 文案 + 支持格式列表（RAW/JPEG/PNG/TIFF/JPEG-XL/AVIF），实现无格式列表且文案不同；FilmstripEmptyState 组件为死代码（FilmstripPanel.tsx:20-33 未引用，产品空态由 ImageList 内置分支呈现）
- **[GD-045]** partial — 缺 Open 与 Reject 项（后端 FileEntry 无 reject 字段）；Rate 非 1-5 星子菜单而是 prompt 输入数字（ImageCard.tsx:190-205）；Add to Group 非已有分组子菜单而是 prompt 组名（171-187）；Set Tags 为 disabled 占位（206）。另有 hover 星级快捷（255-267）等效补足评星入口
- **[GD-046]** partial — Rename、Delete 有（按钮文案为 'Delete' 非 'Delete Group'，等效）；缺 'Add Files' 子菜单；另有额外 Color 项
- **[GD-047]** partial — faq 声称的 12 种 RAW（DNG/CR2/CR3/NEF/NRW/ARW/SR2/RAF/ORF/PEF/RW2/X3F）中，魔数检测器只识别 dng/cr2/nef/arw/raf（format.rs:30-62），对话框过滤器只含 raw/arw/cr2/dng（files.rs:624）——CR3/NRW/ORF/RW2/PEF/SR2/X3F 无法从文件选择器导入、拖放后 dete
- **[GD-048]** partial — 后端 7 种格式全支持，但设置对话框下拉仅 6 项，缺 WebP（SettingsDialog.tsx:426-431）；heif writer 同时注册 heic 扩展，对话框过滤器有 heif 无 heic
- **[UI-301]** partial — EditLayout.tsx:61,75 默认宽 240（规格 272）、范围 160-480（规格 180-400）且无折叠态——规格仅 Library 模式完整满足，Develop 模式降级
- **[UI-302]** missing — 孤立组件：FilmstripPanel 渲染顺序为 Toolbar/FilterBar/SortBar/GroupChips/MultiSelectBar/ImageList，无标题头——LIBRARY 标题与计数实际未显示在任何视图
- **[UI-307]** partial — 规格 All/Raw/JPEG/Other 四档，实现仅 All/Image/RAW 三档（FilterBar.tsx:83-85；filterType 类型 'all'|'image'|'raw'，useFilmstripStore.ts:50）——缺 JPEG 与 Other 档
- **[UI-312]** partial — 左上角选中序号未实现——ImageCard.tsx 无序号渲染逻辑（规格要求左上角序号），仅虚线边框满足
- **[UI-316]** partial — ①三态只实现黄色实心 1 态：空心继承圆类 overrideDot（:108-117）与紫色表达式类 overrideExpression（:122-125）均已定义但无渲染路径（:270 条件仅 has_override）；②FileEntry（types/image.ts:18）无表达式/继承状态字段，后端 files.rs 亦无对应数据——数据模型即缺两态
- **[UI-319]** partial — 规格要求空态含 Import 按钮，实现仅文字提示 'Click Import or drag files here'（ImageList.tsx:242-244），无按钮——用户需去工具栏点 Import
- **[UI-320]** partial — 规格要求扫描目录时也显示灰色脉冲骨架，实现用 Fluent Spinner（ImageList.tsx:204）而非骨架；缩略图读取骨架已满足
- **[UI-325]** missing — 设计交互表'拖拽文件到 Filmstrip → 导入文件'完全未实现；文案误导用户以为可拖入。main.tsx:34-37 的 __TEST_ADD_FILES 仅 DEV 测试钩子，非真实拖放入口
- **[UI-326]** partial — selectAll 命名接口为死代码（useFilmstripStore.ts:95-98）；Develop 模式 filmstrip 无法全选文件

### F6 设置/批处理/事件（66 项）

- **[GD-120]** partial — batch-processing.md 要求 PROGRESS 面板显示当前处理文件名(📄 DSC_0045.CR2)，实现仅在队列 processing 行显示文件名；elapsed/ETA 为真实值无问题
- **[GD-121]** degraded — 后端阶段推导 saw(code)→done 或 pending，从不产生 running 状态和进度百分比；UI 的 running 渲染分支成为死代码；completed 时全 done 1.0
- **[GD-129]** partial — 设置 Output 页签为装饰性配置；默认输出目录'.'与设计一致；实际输出路径=output_dir.join(原文件名)
- **[GD-132]** partial — 设计'各格式编码参数可调'在 File Output 节点参数面板+writers 层成立，但设置对话框的默认编码参数不进入批处理
- **[GD-138]** partial — 单文件重试 ✓；'重试仅处理失败文件不影响已成功' ✓(batch_retry 只选 failed 项)
- **[GD-141]** partial — 文档流程为操作指南性质,核心支撑(历史持久化/状态查询)存在,但逐项移除与重启后日志查看不完整
- **[GD-142]** partial — 运行状态反映不完整——StatusBar 只显示队列数,无运行/暂停指示;可切换模式继续工作 ✓
- **[GD-143]** missing — Space/Escape 批处理快捷键均未实现
- **[GD-144]** partial — presets_save 支持更新(presets.rs:35-39)；BatchControls Preset 下拉不能切换已存预设(恒当前管线)
- **[GD-145]** partial — 
- **[GD-146]** partial — >5000 文件分批为文档建议非代码功能；设置对话框 worker_threads 为装饰性字段
- **[GD-149]** partial — 设置保存链路真实(合并写 F15+原子写 F17)；runtime 消费点不足导致多数设置仅持久化不生效
- **[GD-150]** partial — 假接线：设置保存后对实际防抖等待时间零效果（usePipelineStore.ts:524 硬编码 50ms）；滑块 min=0 与规格 50ms 不符；General 页另有 0-1000 的 debounceMs 滑块与其联动（SettingsDialog.tsx:176-185）
- **[GD-151]** partial — 规格'修改立即生效无需重启'未满足：settings_set 只 merge+save，不调 set_cache_budget_mb，新预算须重启后才生效（state.rs:112-120 仅在 load() 应用）；前端描述文案写'Maximum disk space'与规格'LRU 内存预算'措辞不符（SettingsDialog.tsx:233）
- **[GD-153]** degraded — 规格'切换后需重启生效'前提失效——即使重启，解码仍走同一 libraw-rs 绑定；两引擎选项是假开关；另规格选项名'LibRaw/libraw-rs'与 UI 文案'LibRaw RS'（SettingsDialog.tsx:317）有出入
- **[GD-154]** partial — 范围 1-32 不符规格 1-64；默认 8 硬编码非 CPU 核心数（types/settings.ts:72）；'控制批处理与缩略图并行线程'与'修改立即生效'均未实现
- **[GD-155]** partial — 范围 128-16384/step128 不符规格 512-32768；默认 4096 非'系统可用内存 50%'；'为 DAG 处理引擎内存上限'未接线
- **[GD-156]** partial — 缺 WebP 选项（OutputFormat 类型 6 项，规格 7 项 types/settings.ts:3）；目录无文件夹选择器按钮（规格'文件夹选择器或直接输入路径'，仅直接输入）；'用于新建 File Output 节点'未实现
- **[GD-157]** partial — JXL Distance 范围 0.1-5 不符规格 0-15（0=无损语义不可达，min 0.1）；AVIF/HEIF min=1 不符规格 0-100；参数不用于任何实际编码
- **[GD-159]** partial — 规格'启动时扫描该目录所有子目录加载 manifest.json'完全不存在；默认值空串而非 ~/.imgcore/plugins/；无文件夹选择器
- **[GD-161]** partial — 重启语义空转：需重启项（RAW/插件目录）重启后仍无行为差异；立即生效项中防抖/线程/输出默认值不生效；UI 缺少规格要求的重启提示
- **[GD-162]** degraded — 规格四级覆盖层级全部缺失：无 Template/Group/Manual 层级数据与写入路径；ContextBar 名称/位置与规格（ParameterPanel 顶部 T/G/I/M）不符，实际是 Filmstrip 分组过滤工具条
- **[GD-163]** degraded — 优先级解析退化为两态（有覆盖/无覆盖）；无继承链概念；baseValue 即当前 node.params 值，与层级无关
- **[GD-164]** degraded — 黄色实心圆/灰色空心圆按规格存在（OverrideDot.tsx 纯色圆），但'蓝实心圆+f(x)'永不可达；三态样式只实现两态可达
- **[GD-165]** missing — T/G/I/M 层级切换入口整体缺失；Group 层只在 ContextBar 用作筛选器
- **[GD-166]** partial — 规格'Inherited 状态下 Widget 显示继承值但只读（灰字）'未做——控件始终可编辑（ControlPanel.tsx:114-115 注释明确'覆盖模式下未覆盖参数行保持可编辑'）；无 OverrideDot 点击创建覆盖路径（dot 无点击处理）
- **[GD-167]** missing — Reset 功能另有入口（ParameterPanel.tsx:80-95 handleResetOverrides 按钮恢复 originalValue），但无菜单/继承链/Edit Expression
- **[GD-168]** missing — ParamRow.tsx:203-210 的 expressionHint 仅死代码（overrideMode==='expression' 永不传入）；设计全部表达式能力未实现
- **[GD-169]** degraded — Image 覆盖隔离性半失效：覆盖值写入共享 node.params 后，其他照片参数面板显示被污染值；Apply/Reset 语义含糊（apply 只是退出 override 模式，ParameterPanel.tsx:75-78）
- **[UI-1006]** partial — 语言字段可保存可读回，但全库无 i18n/文案字典，界面语言实际不生效——规格'界面语言三选一'仅有控件与持久化。
- **[UI-1007]** partial — 设置仅持久化；实际预览防抖恒为 50ms（usePipelineStore.ts:507 setTimeout 无设置引用）。控件类型为 Slider，规格为数字输入。
- **[UI-1009]** partial — 仅持久化+system_info 展示；预览缓存为前端概念，无对应后端缓存实现消费该上限。
- **[UI-1010]** partial — 说明文字为 'Automatically clear expired cache entries'（规格：退出时清空），语义亦不同；字段仅持久化。
- **[UI-1011]** degraded — 双重降级：选项为 LibRaw/LibRaw RS（规格要求 libraw/rawspeed）；后端解码路径（imgcore-io/src/readers/raw.rs）不按该设置选引擎。
- **[UI-1012]** partial — 仅持久化；并行执行线程数不受控于该设置。
- **[UI-1013]** partial — 仅持久化，无内存预算机制消费。
- **[UI-1014]** partial — 仅持久化；说明文字声称 'Use GPU ... when available'，实际无 GPU 执行路径。
- **[UI-1015]** partial — 下拉 6 选项齐全且持久化；但无任何导出命令消费该默认值。
- **[UI-1016]** partial — 范围 1-9 正确、持久化真实；无编码消费点。
- **[UI-1017]** partial — min=1（规格 0-100）；仅持久化，无编码消费。
- **[UI-1018]** partial — min=1（规格 0-100）；仅持久化，无编码消费。
- **[UI-1019]** degraded — 规格为 Path Input（浏览对话框），实现为普通文本 Input 无目录选择；保存值不被批处理/导出使用。
- **[UI-1021]** partial — 仅持久化；插件加载目录固定为默认路径，规格'外部插件加载目录'不生效。控件为普通 Input 非 Path Input。
- **[UI-1022]** partial — 仅持久化；日志等级不受该设置控制（logging.rs:try_from_default_env）。
- **[UI-1023]** partial — 仅持久化；日志文件轮转上限不生效。
- **[UI-1024]** partial — 对话框编辑走本地 state 不触发 isDirty；无 '未保存' 视觉指示；Reset 也不置 dirty。
- **[UI-1025]** partial — 保存链路真实完整；重启提示逻辑缺失（无 theme/language 变更检测与提示弹窗）。
- **[UI-1028]** partial — 规格要求 '如有未保存修改则先提示确认'，实现为静默放弃，无任何确认对话框。
- **[UI-1029]** partial — settings_changed→loadSettings 链路真实；Toast 成功通知缺失。注意 SettingsDialog 内保存后 onClose 先于事件回调，重读结果与 local 无冲突。
- **[UI-109]** missing — TitleBar.tsx:166-175 只有后端连接指示器；usePluginStore.isLoading 为死状态（仅 stores.test.tsx:1124-1138 断言其 setter）
- **[UI-1115]** partial — 设计文档 3.4 参数表要求 Retry Delay Number 默认 5s；实现仅保留默认值直通后端，无设置入口（BatchControls.tsx 仅有 Concurrency/Retry/On Error 三项）
- **[UI-1117]** stub — 设计 Default / High Quality / Web Export 三预设下拉；实现无 presets 列表数据源、无切换功能，为明确占位（BatchControls.tsx:150-154 注释）
- **[UI-1118]** stub — 设计 None/Template/Group 三选；实现为纯占位，后端亦无该契约（对比 useOverrideStore 是 Develop 内部按图片覆盖，与批处理覆盖层级无关）
- **[UI-1121]** missing — 设计'点击队列项在右栏显示该文件详细状态与错误信息'；错误信息仅内联显示在行内（BatchQueueRow.tsx:185-187 errorText），点击无响应
- **[UI-1124]** missing — stores.md 设计的 setOutputDir action 与设置 UI 均未实现；批输出固定落在启动目录 '.'；后端 output_dir 参数能力闲置
- **[UI-1206]** partial — FileMetadata 类型含 path/mtime（frontend/src/types/image.ts:5-8）且后端返回，但 UI 不展示这两行；设计要求四项（路径/尺寸/大小/修改时间）仅实现两项（尺寸/大小）
- **[UI-1403]** degraded — 后端 events.rs:50 ThumbnailReady 枚举定义后无任何 emit 调用点（全 crates 搜索仅定义处）——thumbnail_ready 事件永不触发，前端监听为死接线；核心功能由 files_thumbnails 请求-响应等效达成。缓存键控为单 file_id（设计 file_id:size 双键），尺寸不一致经 ImageList.tsx:150-157 清条目重
- **[UI-1404]** partial — ①后端 events.rs:52 LogError 枚举零 emit 调用点，事件不可达（错误日志实际由 log_entry 桥 log_buffer.rs:268 承担）；②前端处理仅入 log store + console.warn，设计要求 fatal/error 级 5s Toast 未实现；③'加入批处理日志'实为统一 useLogStore（useBatchStore.addLog 
- **[UI-1405]** partial — ①后端恒发射 state_kind="library"（main.rs:157 硬编码），batch 类型不发；②前端 onStateChanged 忽略 payload，未按 state_kind 区分，仅 loadFiles 不刷分组（设计要求 batch/library 均刷文件+分组）；③'pipeline 类型用于持久化确认'分支未实现
- **[UI-1406]** partial — Toast 确认缺失——SettingsDialog 自身不监听 settings_changed（rg 无命中），设计要求'弹 Toast 确认'未实现；重新 fetchSettings 链路真实（hasLoaded 标志确保后续加载）
- **[UI-1407]** degraded — ①无组件级通用 useTauriEvent<T> hook——全部事件集中在 App 级单点注册，BatchView/SettingsDialog 等组件不自行监听（设计文档的组件级监听模型未实现）；②useRef 保持最新 handler ✓、卸载 unlisten ✓，但 handler 内无 try/catch 错误隔离（events.ts:33-69 switch 直接调用，store 回
- **[UI-1408]** partial — 5s 周期 ✓、connected/disconnected ✓；设计要求的 2s 超时未实现（ping 无 timeout 配置），reconnecting 中间态不存在（backendStatus 仅 connected/disconnected 两态）
- **[UI-1409]** partial — ①StatusBar 自身无重连按钮（Retry 按钮在 Filmstrip 列表区，且无文件时不可见）；②设计要求的'自动重试 3 次后仍失败提示'未实现（无自动重试逻辑）；③TitleBar 也有 backend 指示器（TitleBar.tsx:166-175），两处指示冗余
- **[UI-1410]** missing — 设计 events.md:588 的命令超时 Toast（30s 阈值）完全未实现
- **[UI-1411]** missing — 设计 events.md:589 的参数校验失败红框+tooltip 未实现；错误值提交后端后被拒绝仅弹通用 Command failed toast（Toast.tsx:110-127）
- **[UI-1412]** missing — 设计 events.md:590 的后端 panic Toast + 查看日志按钮未实现；Toast 组件虽支持 action 按钮（Toast.tsx:66-72）但无调用点

### F7 组件库（10 项）

- **[UI-1501]** degraded — Fluent Button 提供 primary/subtle/danger appearance + size small + loading + disabled（可覆盖设计 6 变体中的 4 种），但 warning/icon 变体与 fullWidth 属性无对应；component-tree.md 声称的 6 变体 Button 组件不存在
- **[UI-1502]** partial — 设计 5 态（idle/loading/success/error/warning）：loading 以 processing 命名等效；info 为额外变体；size 尺寸调整 prop 未实现（固定 8px）
- **[UI-1503]** partial — 设计 5 变体含 info——info 变体缺失；size 尺寸调整未实现（固定 8px 字号）
- **[UI-1504]** missing — 设计 component-tree.md:216 的 ProgressBar（default/success/warning/error + indeterminate + showLabel）完全未实现
- **[UI-1505]** missing — 设计 component-tree.md:203 Panel（标题栏+折叠按钮+内容区）未实现；SidebarHeader 是侧栏头专用组件（无折叠按钮，rg 无命中）
- **[UI-1506]** missing — 设计 component-tree.md:205 Toolbar（子元素左/中/右对齐）未实现；FilmstripToolbar/PipelineToolbar 为业务组件
- **[UI-1507]** partial — 设计 Dialog 要求 title prop + 内置关闭按钮：Modal 无 title prop、无显式关闭按钮（仅遮罩点击/Esc 关闭）；各使用组件自行补标题栏
- **[UI-1508]** partial — Suspense fallback 为纯文本 'Loading...'（App.tsx:216），设计要求'加载旋转指示器'（LoadingSpinner）未实现
- **[UI-1509]** partial — 边界态缺失：①ImageList 过滤无匹配结果时显示通用空态'Import images to get started'（无'无匹配结果'提示）；②PreviewCanvas 错误态无'重试'按钮（设计要求 Failed to load + 重试）；③ParameterPanel 无多选'--'占位（仅支持单 selectedNodeId）；④PipelineEditor 正常空态画布无'Dra
- **[UI-714]** missing — 设计 2 节组件树中 AuxView 完全缺失。

### F8 键盘体系（10 项）

- **[BE-294]** degraded — 注册 22 个绑定不满足'24+'规格；Ctrl+O (App.tsx:162-164) 与 Ctrl+L (157-160) 为 console.warn 占位；文档快捷键 Ctrl+I (Import, docs/guide/quickstart.md:75, interface.md:339) 未注册；无任何 e2e/单测覆盖快捷键
- **[GD-170]** missing — 多选时参数面板仍显示 activeImageId 单图的值，无 '--' 占位、无半覆盖 OverrideDot 样式（OverrideDot.tsx 无 half 状态）
- **[GD-171]** missing — 多选编辑只作用于 activeImageId，其他选中照片无覆盖变更
- **[GD-172]** stub — 规格'有 Image 层覆盖显示黄色、表达式覆盖显示蓝色'均不可达；文件元数据流（files_list/files_metadata）不携带覆盖信息
- **[GD-173]** missing — OverrideDot 仅有 active 属性（视觉高亮），全部交互行为缺失
- **[GD-174]** missing — 无层级概念导致'在正确层级修改'无从谈起；文档故障排除流程无对应 UI 支撑
- **[GD-175]** partial — Ctrl+O 按下仅打日志（App.tsx:162-164 注释'预设选择 UI 未接线'）；Ctrl+I 导入、Ctrl+E 批处理导出、'?' 帮助无绑定；Escape 不处理全屏退出（依赖浏览器原生）
- **[GD-176]** partial — 规格 10 项中 4 项缺失（Ctrl+F、Backspace、Tab/Shift+Tab、/）；Ctrl+A 在 develop 模式语义为全选节点而非 Filmstrip 全选（与规格'Filmstrip 作用域 Ctrl+A 全选'不同）
- **[GD-177]** partial — 设计 13 项中仅 ←/→ 与 Ctrl+0（语义错位：作用于 DAG 编辑器而非预览）可用；Space 对比模式、F11、F/Z、覆盖 5 键全部缺失
- **[GD-178]** partial — 分派键是 mode 而非'是否有节点选中'：develop 模式下无选中节点时 Delete 无效果，不删除选中文件（与规格'无节点选中时删除选中文件'存在差异）；Backspace 无绑定

### F9 Stores/架构（14 项）

- **[GD-181]** partial — 五项原因中'输入端口被占用需先删旧连接'无后端强制（React Flow 层面单 handle 单连接会替换旧边，但后端 edges 可并存）；'管线缺少 Image Input 起点'无专项校验
- **[GD-183]** partial — 智能防抖'拖拽中 50ms 刷新、停止后 300ms 刷新'仅实现前半（固定 50ms）；防抖值不可配置（见 GD-150）；'减少节点/先裁剪'为操作建议
- **[GD-187]** partial — 文档称 6 个 AppEvents，实现 7 个变体（多 LogEntry）；thumbnail_ready（文档 E3 点名）与 log_error 无发射点——缩略图实际走 files_thumbnails 轮询路径，事件仅作备用
- **[GD-189]** partial — color/path/point/size/mask_hls/lensfun/rectangle/brush/custom 未实现——ParamRow.tsx 注释承认 'color' 类型参数回落到 TextWidget；后端推断永不产出 'color'/'path'
- **[UI-1301]** partial — stores.md 设计的会话字段（sessionId/startedAt/initializeSession）、setPluginStatus、openSettings/closeSettings（store 内）未实现；settingsOpen 由 TitleBar 组件管理，功能等效但不在 store
- **[UI-1302]** missing — stores.md 跨 Store 交互协议（setMode 重置相关 Store）未实现；且 sendToBatch（useAppStore.ts:224-240）进入 batch 模式后不清空文件选择
- **[UI-1303]** missing — stores.md 初始化流程要求'应用启动生成会话 UUID 与启动时间戳'；当前无会话概念
- **[UI-1306]** partial — executionTimeMs 缺失（无执行耗时展示）；canUndo/canRedo 计算属性缺失（undo 可用性由 undoStack.length 隐式体现）；autoLayout 无实现（Ctrl+L 为 TODO 占位 console.warn，App.tsx:158-160）；undo/redo 为手写栈（设计 zundo temporal 中间件，等效）
- **[UI-1307]** partial — 设计四级覆盖（template/group/image/manual）的 activeLevel、setExpression、getOverrideState、继承链计算（LEVEL_PRIORITY）全部缺失；getEffectiveValue 为单层 override ?? baseValue（:80-83）；实现为按图片覆盖（V1 架构），非批处理层级覆盖
- **[UI-1310]** partial — 架构为全局单管线（后端无 per-file 管线存储，active_pipeline 唯一），'添加/选择文件时自动加载第一个文件的管线图到 PipelineStore'未实现；等效功能为文件切换时预览重算（含 previewFileId 匹配守卫 usePipelineStore.ts:605 防旧文件渲染图串台）
- **[UI-1311]** partial — 与设计差异：①覆盖层级系统为单级（enabled 开关 + activeImageId），设计要求的 4 级层级（template/group/image/manual）与 activeLevel 未实现（useOverrideStore.ts 无 activeLevel/setExpression）；②useEffect 联动的是文件变化而非节点选中变化（设计称'节点选中变化时 useEffec
- **[UI-1313]** partial — ①串行 await 而非设计要求的并行触发（4 个加载逐个等待，总耗时累加）；②useAppStore 无 pluginStatus 字段，'完成后置 pluginStatus ready'未实现——TitleBar 的插件指示器实为后端连接状态指示器（backendStatus）；③启动失败仅 console.warn + toast（App.tsx:120-127），不阻断渲染 ✓
- **[UI-1314]** missing — 设计文档 events.md:248-354 的 useTauriCommand（loading/error/data/execute/reset/immediate）完全未实现；loading/error 状态改由各 store 自行维护（如 usePluginStore.isLoading、useBatchStore.isLoading）
- **[UI-1315]** missing — 设计 events.md:556-581 的 executeWithRetry（最多 3 次、1s/2s/4s 指数退避、校验错误不重试）未实现；仅 batch 参数中的 retryCount:3 为批处理重试语义（types/api.ts:39），与命令级自动重试无关

### F10 窗口布局（22 项）

- **[UI-001]** missing — crates/imgcore-tui/tauri.conf.json:13 默认窗口为 1920×1440（非规格 1500×920）；缺 minWidth/minHeight=1280×720、首次启动居中；窗口圆角 12px 无法在 Tauri 配置层表达（OS 原生装饰下由系统决定）
- **[UI-002]** missing — 规格要求窗口位置/尺寸/最大化状态保存到 localStorage 并恢复——完全未实现
- **[UI-004]** partial — 规格要求 150ms 淡入淡出；实现仅为切换后视图 150ms 淡入，无退出动画（App.tsx:43-49）
- **[UI-007]** partial — App.tsx:216 fallback={<div style={{padding:40,textAlign:'center'}}>Loading...</div>}，规格要求 LoadingSpinner 兜底——组件存在（components/shared/Spinner.tsx）但未使用
- **[UI-015]** partial — LibraryView.tsx:38 ResizablePanel 未传 collapsed/onToggleCollapse，Ctrl+\ 仅 Develop 生效；规格为全局布局行为
- **[UI-018]** missing — 规格要求双击分隔条切换到内容理想尺寸、拖拽 ≤20px 吸附——无任何代码
- **[UI-019]** degraded — 规格要求 F6 移动焦点到下一个面板（Filmstrip/Content/Panel 循环）并 Ctrl+F6 激活面板内首个可聚焦元素；实现与规格语义不一致——F6 变相为模式切换快捷键，面板焦点循环缺失
- **[UI-020]** partial — 规格明确 'Ctrl+=/-/0 分别控制预览缩放放大、缩小、复位到 100%'；实现控制 DAG 编辑器缩放。PreviewView 有自己的 zoom 状态与缩放滑杆（PreviewView.tsx:314-342）但未接入全局快捷键
- **[UI-022]** missing — 规格要求 role=separator/aria-orientation/aria-valuenow/tabIndex=0——全缺
- **[UI-023]** missing — ←/→ 10px、Shift 50px、Home/End 跳转 min/maxSize——无实现
- **[UI-024]** partial — 规格要求 filmstripWidth/paramPanelWidth/centerSplitRatio/折叠状态全部持久化且 1s debounce 自动保存；实现只存两个宽度、无 debounce（每次 setSize 即写）、折叠与中央比例丢失
- **[UI-025]** missing — 窗口 <1024px 自动折叠右侧 Panel、<600px 预览画布以缩放图标代替图像——均未实现
- **[UI-026]** missing — 面板宽度为绝对 px（DevelopView.tsx:77-108），窗口尺寸变化不按比例缩放；拖拽中快捷键处理亦无
- **[UI-027]** partial — 规格要求 Escape 全局取消当前操作或关闭弹出面板；实现仅清除选择（App.tsx:183-186）+ Modal 自有关闭，拖拽中/多选批量操作的取消语义未覆盖
- **[UI-028]** partial — 规格矩阵 4 组件×4 态共 16 格，实现约 10 格：无 Retry 按钮（Preview/BatchQueue）、无 DAG 空态引导与节点红色边框、无 Filmstrip 破损图标错误态；参数加载失败态无专用呈现
- **[UI-202]** partial — connecting 态为死分支：useAppStore.ts 中 backendStatus 仅被写入 'disconnected'（:107 初始）与 ping 后的 'connected'/'disconnected'（:245-247），'connecting' 从未被 set——黄态永不出现（降级）
- **[UI-205]** partial — 两处与规格不符：①位置——设计在左段，实现在右段（StatusBar.tsx:149-154）；②格式——设计 '6 files in queue'，实现 '{n} queued'
- **[UI-207]** partial — ①缺 Browsing 状态——pipelineState 仅 4 态（usePipelineStore.ts:39），设计 5 态；②Completed 颜色不符——:127 中 done 落入 neutralFg4 灰（设计为 successFg 绿）
- **[UI-208]** partial — ①>80% 黄 / >95% 红阈值变色未实现——ramText 恒 neutralFg2（StatusBar.tsx:52-54,133）；②loadSystemInfo 仅启动调用一次（App.tsx:119），RAM 不随 5s 健康轮询更新，长时间运行显示过期快照
- **[UI-209]** partial — Batch 进度% 未实现——Batch 模式右段显示的是 queued 数（StatusBar.tsx:149-154）而非处理进度；Develop 缩放链路真实
- **[UI-210]** partial — 仅 Develop 模式显示（StatusBar.tsx:134 条件 mode==='develop'），设计要求 Develop/Library 双模式显示，Library 模式下右段为空
- **[UI-211]** partial — 仅 Develop 模式显示（StatusBar.tsx:134），Library 模式缺失（设计要求 Develop/Library）

### C1 CI 质量门禁（9 项）

- **[BE-204]** partial — CI 仅生成并上传覆盖率报告，无 'line coverage >= 80%' 阈值断言(不达标不失败)；acceptance-checklist.md 第 1 项仍为 ⬜ 未通过状态；实际覆盖率数字未验证(需完整编译 workspace 含 lcms2/libraw 等系统依赖，未执行)
- **[BE-207]** missing — 视觉回归基线完全缺失；若需可基于 Playwright screenshot 补建基线目录
- **[BE-209]** partial — ci-linux.yml:29-32 / ci-windows.yml:22-25 的 clippy/fmt 门禁与本地复现结果冲突（见 BE-214/215）；仓库未配置 git remote，绿色状态无证据
- **[BE-214]** partial — scheduler.rs:143 `invalidate_downstream(&mut *g, id)` 应改 &mut g；interpolate.rs 约 :369 `for c in 0..3` 索引循环应改 enumerate（clippy 输出附修复建议）
- **[BE-215]** partial — 145 处 diff；HEAD 版本采样（heif.rs、batch.rs）同样不过 fmt，说明非仅未提交工作树问题；CI fmt 门禁（ci-linux.yml:32）会红
- **[BE-216]** missing — 依赖漏洞审计零覆盖；建议在 CI 增加 cargo-audit 步骤（或 cargo deny）
- **[BE-239]** partial — 修复点：scheduler.rs:143 `&mut *g`→`&mut g`；interpolate.rs 索引循环→enumerate；随后 cargo fmt 全量格式化并提交
- **[BE-242]** partial — 验收要求『无警告』未满足：5 个 warning（frontend/src/components/widgets/CurveWidget.tsx:70,86 导出 lutToPoints/pointsToLut 非组件；frontend/src/main.tsx:12,34 仅导出组件 + any）。exit code 0 故 CI 绿，但严格按验收标准为 partial
- **[BE-243]** partial — 验收『prettier --check src/ 格式通过』未满足：103 个文件报 Code style issues（含 stores/*.ts、types/*.ts、styles/*.css）。项目从未执行 prettier --write 收口；CI 也未纳入 prettier 检查


## 152 条审查发现 → 模块映射

| 模块 | 条目数 | 关键项 |
|---|---|---|
| B1/B11 | 2 (h0/m1/l1) |  |
| B11 | 1 (h0/m0/l1) |  |
| B12 | 3 (h0/m2/l1) |  |
| B13 | 2 (h0/m2/l0) |  |
| B15 | 6 (h0/m1/l5) |  |
| B16 | 7 (h0/m2/l5) |  |
| B2 | 4 (h0/m1/l3) |  |
| B5 | 8 (h0/m3/l5) |  |
| B5/P0-B | 5 (h1/m2/l2) | 本次变更在 pipeline_set_params 加校验时删除了 dirty.store(true)+save()，参 |
| B7 | 7 (h1/m5/l1) | 插件子系统仍未接线：#159 确认未修复——imgcore-plugin 工作树零变更，LoadedPlugin::lo |
| B8 | 1 (h0/m0/l1) |  |
| B9 | 2 (h0/m0/l2) |  |
| C2 | 5 (h0/m0/l5) |  |
| C3 | 4 (h0/m0/l4) |  |
| Cargo.lock | 1 (h0/m0/l1) |  |
| F1 | 5 (h1/m1/l3) | 四级覆盖系统（All/Template/Group/Image + setOverrideV2/activeLevel/ |
| F2 | 6 (h0/m2/l4) |  |
| F2/F9 | 17 (h3/m6/l8) | setNodeParams 防抖 flush 后仅在 fileId && pipelineId 均非空时才 trigge; preview_request 触发被 pipelineId 非空守卫阻断：pipelineId 仅由 loadPipe; preset 流程下预览渲染陈旧图：参数编辑经 pi |
| F3 | 3 (h0/m0/l3) |  |
| F4 | 5 (h0/m0/l5) |  |
| F5 | 12 (h0/m4/l8) |  |
| F5/B16 | 2 (h0/m1/l1) |  |
| F5/F6 | 3 (h0/m1/l2) |  |
| F6 | 14 (h0/m4/l10) |  |
| F6/F10 | 3 (h0/m1/l2) |  |
| F9 | 8 (h0/m3/l5) |  |
| LogMonitor.ts | 1 (h0/m0/l1) |  |
| Modal.tsx | 1 (h0/m0/l1) |  |
| P0-A/B13 | 4 (h1/m1/l2) | files_set_rating 双字段全量覆盖 + RatingEditor 部分字段提交的契约不匹配：未评分文件设色 |
| P0-C/B16 | 2 (h0/m2/l0) |  |
| check.sh | 1 (h0/m1/l0) |  |
| degradation.ts | 1 (h0/m0/l1) |  |
| index.ts | 2 (h0/m0/l2) |  |
| mod.rs | 1 (h0/m0/l1) |  |
| presets.ts | 1 (h0/m0/l1) |  |
| release.yml | 1 (h1/m0/l0) | release 工作流 cargo tauri build 步必败：tauri.conf.json 的 beforeBu |
| useBatchStore.ts | 1 (h0/m0/l1) |  |
| useSettingsStore.ts | 1 (h0/m0/l1) |  |

### 逐条

#### B1/B11（2 条）

- **[medium]** `crates/imgcore-tasks/src/execution.rs:79` 上次审计计划性跳过的 #88/#119 仍未处理：库层日志发射点（node_skipped/params_applied/evaluate_start/evaluate_done、imgcore-io decode_done/encode_done、ops-builtin op_process）全部
- **[low]** `crates/imgcore-tasks/src/execution.rs:99` 管线含 image.output 节点时批处理双写：图中 FileOutput 写节点参数里的固定 destination（多文件并发互相覆盖、可绕过 src≠dst 防护直接覆盖源图），再叠加 BatchTask 写 output_dir

#### B11（1 条）

- **[low]** `crates/imgcore-dag/src/persistence.rs:54` PersistedEdge.src_port/dst_port 后端必填（无 serde default），前端 PersistedEdge 类型声明可选且注释称'可缺省兼容'——边端口缺失时 pipeline_set_graph 显式反序列化失败（当前创建路径均有端口兜底，属潜在风险）

#### B12（3 条）

- **[medium]** `crates/imgcore-tui/src/main.rs:22` 状态文件路径为相对 cwd 的 "imgcore-state.json"，重启恢复（含预设）依赖启动目录稳定，从不同目录启动应用则此前保存的全部预设/图库/设置不可恢复
- **[medium]** `crates/imgcore-tui/src/state.rs:118` thumbnail_cache_mb 仅在启动 load() 时应用缓存预算（set_cache_budget_mb），settings_set 保存后不重新应用，对话框改值需重启才生效
- **[low]** `crates/imgcore-tui/src/main.rs:181` files_read 命令已注册但前端 filesApi.read 零生产调用点，整条 read 链路为死代码

#### B13（2 条）

- **[medium]** `crates/imgcore-gps/src/providers/baidu.rs:71` Baidu geocode 在 status==0 但 result.location 缺失/非数值时 unwrap_or(0.0) 静默返回 (0,0)——#156 同类缺陷仅修复 google 路径，baidu 经本次 system.rs:145 新接线进入真实链路
- **[medium]** `crates/imgcore-gps/src/providers/gaode.rs:24` Gaode reverse_geocode 既不做 validate_lat_lon 度数域校验（google.rs:25/baidu.rs:25 均有），也不检查高德 status 字段——#158 修复未覆盖 gaode 路径，lat=999 直达 API，失败响应误报 MissingField

#### B15（6 条）

- **[medium]** `crates/imgcore-tui/src/events.rs:50` AppEvent::ThumbnailReady 与 LogError 两个变体全仓库零发射点，docs/audit-2026-08-02-fix-status.md 第74/112条却标记 fixed，修复落地不实
- **[low]** `crates/imgcore-tui/src/events.rs:50` AppEvent::ThumbnailReady 事件全仓零发射点：前端 events.ts:41-43、App.tsx:78-80、useFilmstripStore.ts:287-297 消费链路完整但事件永不到达，属死代码（主链路走 invoke 轮询不受影响）；且前后端契约不一致——后端 i
- **[low]** `crates/imgcore-buffer/src/lib.rs:11` 模块文档 'ICC profile 句柄(占位实现)' 与实现不符：F33 后 IccProfile 已是字节透传容器并有完整文档化 rationale，lib.rs 注释未同步属过时文档
- **[low]** `crates/imgcore-schema/src/widgets.rs:46` WidgetContext/WidgetHandle 为空占位结构体（注释声明 Placeholder），CustomWidget 仅 plugin manifest 引用——SP1 插件子系统未接线的声明设计
- **[low]** `crates/imgcore-tui/src/events.rs:50` ThumbnailReady 与 LogError 变体仍零构造点（#112 仅修复 5 个变体），前端 events.ts 对应监听分支为防御性死代码——日志 UI 中 log_error 分支永不触发，缩略图靠 files_thumbnails IPC 轮询降级（无事件驱动）
- **[low]** `crates/imgcore-tui/src/events.rs:50` AppEvent 变体 ThumbnailReady/LogError 全仓库零发射点——前端 events.ts:41-62 的 thumbnail_ready/log_error 分支与 useFilmstripStore.onThumbnailReady 为死接线（审计 #60/#74 仅修前

#### B16（7 条）

- **[medium]** `crates/imgcore-tui/src/runtime.rs:10` worker_threads/raw_engine/default_output_format/log_level/max_log_size_mb/preview_cache_mb/auto_clear_cache/gpu_acceleration/language 九个持久化字段全仓零消费点（装饰
- **[medium]** `crates/imgcore-state/src/settings.rs:52` 本次工作树新增 plugin_directory 设置字段零消费点，SettingsDialog UI 提示'Custom directory to load plugins from'，后端无任何代码读取该目录，用户设置后无效
- **[low]** `crates/imgcore-tui/src/commands/system.rs:105` system_diagnostics 的 cache_hit_ratio 恒硬编码 0（注释声明'无统计源，如实保持 0'）——文档化降级：缩略图缓存命中统计从未实现，指标对前端恒为 0
- **[low]** `crates/imgcore-tui/src/commands/settings.rs:24` 保存设置副作用：settings_set 调用 save() 触发 state_saved_tx → main.rs 转发 StateChanged{library} → 前端 onStateChanged → loadFiles 全量文件列表重载，每次设置保存都伴随一次 files_list IP
- **[low]** `crates/imgcore-tui/src/commands/settings.rs:13` settings_set 无任何参数校验：worker_threads=0/100000、thumbnail_cache_mb=0、default_jxl_effort=999 等越界值直接合并持久化（thumbnail_cache_mb=0 会使已接线的缓存预算归零，全部缩略图不缓存）
- **[low]** `crates/imgcore-tui/src/commands/system.rs:92` system_diagnostics 的 loaded_plugins 字段实为内置算子 ID 列表（op_registry.list()），命名误导——无任何插件被加载
- **[low]** `crates/imgcore-tui/src/commands/system.rs:105` system_diagnostics 的 cache_hit_ratio 恒 0.0（无统计源，已注释声明'如实保持 0'）——如实上报非伪造，但该字段对消费者恒为 0 值

#### B2（4 条）

- **[medium]** `crates/imgcore-schema/src/builtin_schemas.rs:143` white_balance schema 默认 temperature=5500 与实现中性点 6500 冲突（#137 同类漏网）：add_node 以空 params 创建节点，执行层 fill_defaults 填 5500 → temp_frac=-0.286 → 默认添加的白平衡节点 r×
- **[low]** `crates/imgcore-ops-builtin/src/ops/metadata.rs:92` metadata 节点前端仍渲染可编辑 tag/value 文本控件，但任何非空值执行必然 InvalidParam 失败且前端无任何提示/禁用——UI 邀请必然失败的输入（#244 只修了后端明确拒绝，前端契约未同步）
- **[low]** `crates/imgcore-ops-builtin/src/ops/crop_rotate_flip.rs:104` angle 取整到最近 90° 倍数（45° 输入实际旋转 90°），而 schema（[0,360] 连续值）与 UI 滑块（step 0.01）允许任意角度——量化语义未在契约层表达，用户输入 45° 得到 90° 旋转
- **[low]** `crates/imgcore-ops-builtin/src/ops/input.rs:88` registry 骨架算子 process 恒返回 NotImplemented（ImageInput 无 memory image 时 / FileOutput 恒），执行层 build_graph_from_persisted 已替换为真实 MemoryInput/FileOutput——声明设

#### B5（8 条）

- **[medium]** `crates/imgcore-tui/src/commands/batch.rs:298` 批处理输出目录无 UI 配置入口，恒默认'.'（应用 cwd）：图库含 cwd 下文件时 src≠dst 防护（#168 修复）直接拒绝批次且用户无法绕过
- **[medium]** `crates/imgcore-tui/src/commands/batch.rs:539` progress 值域双标：batch_status 轮询路径 items[].progress 为 0.0/1.0，事件路径为 100，BatchQueueRow 均按百分比渲染 → 轮询路径成功项进度条宽 1%、processing 项 0%
- **[medium]** `crates/imgcore-tasks/src/batch.rs:292` batch_started/batch_completed/batch_cancelled 同一逻辑事件经 tracing::info! 与 self.log() 双写日志环（相邻两处、ts 差毫秒），前端指纹去重含 ts 字段故失效，日志 UI 每条批次起止码显示两次
- **[low]** `crates/imgcore-tui/src/commands/batch.rs:650` batch_retry 手动重试上限硬编码 3，与生效参数 params.retry_count 脱钩（retry_count=0 时仍可手动重试 3 次，=5 时 3 次即拒）
- **[low]** `crates/imgcore-tasks/src/batch.rs:386` on_error='pause' 自动暂停不补发 paused 事件：若失败发生在最后一批在途文件（无后续文件完成消息），前端 isPaused 不变，用户需手动再点 Pause 才看到 Resume 按钮
- **[low]** `crates/imgcore-tui/src/commands/batch.rs:499` batch_status 状态推导写回（running→paused）不置 dirty：持久化状态与内存漂移，崩溃/重启后旧批次按 running 恢复显示（实际无活动批次），Start 按钮被锁定直到手动 Stop
- **[low]** `crates/imgcore-tasks/src/batch.rs:171` send_state_event 基于 last_progress 快照补发：pause() 与 run 终点之间调用时快照可能已是终态消息，会把 completed/cancelled 事件改写成 paused 发给前端（5s 轮询后恢复）
- **[low]** `crates/imgcore-tui/src/commands/batch.rs:424` derive_stages 依赖 recent(64) 日志窗口：大文件批次/并发 preview 日志多时早期 decode_done 证据被挤出窗口，运行中阶段状态回退 pending（视觉抖动）

#### B5/P0-B（5 条）

- **[high]** `crates/imgcore-tui/src/commands/pipeline.rs:612` 本次变更在 pipeline_set_params 加校验时删除了 dirty.store(true)+save()，参数变更不再持久化（HEAD 版本有）——调参后未触发其他 save 操作即关闭应用则参数静默丢失，且 auto-save 5 秒轮询因 dirty 未置位永不感知
- **[medium]** `crates/imgcore-tui/src/commands/pipeline.rs:643` pipeline_set_params 成功路径不置 dirty、不调用 save()，后端 auto-save 不触发，纯参数编辑后重启参数丢失
- **[medium]** `crates/imgcore-tui/src/commands/pipeline.rs:629` pipeline_set_params 先写入参数再 schema 校验，校验失败不回滚——非法参数已进内存且前端乐观更新生效，错误返回后状态矛盾并可能被后续 save 落盘
- **[low]** `crates/imgcore-tui/src/commands/pipeline.rs:629` pipeline_set_params 先写参数后校验，校验失败返回错误但非法参数已写入内存（前端 setNodeParams 乐观更新同样不回滚）——非法参数可经后续任意 save 命令落盘，且本地 UI 与后端均停留非法值
- **[low]** `crates/imgcore-tui/src/commands/pipeline.rs:629` pipeline_set_params 先写 node.params 再校验，校验失败返回 Err 但内存已含非法参数且不置 dirty，内存与磁盘分歧，后续 saveGraph 可把非法参数落盘

#### B7（7 条）

- **[high]** `crates/imgcore-plugin/src/loader.rs:35` 插件子系统仍未接线：#159 确认未修复——imgcore-plugin 工作树零变更，LoadedPlugin::load/PluginRegistry/lifecycle 均无生产调用方，仅 imgcore-test-utils 测试引用
- **[medium]** `crates/imgcore-plugin/src/loader.rs:51` #171 确认未修复：库文件名由 manifest.name 拼接（'lib{name}.so'），name 含绝对路径或 ../ 可逃逸 plugin_dir 并 dlopen 任意库，无签名校验
- **[medium]** `crates/imgcore-plugin/src/descriptor.rs:86` #160 确认未修复：process FFI 签名 (ctx, host, output) 无输入图像通道，插件只能写输出无法读输入像素
- **[medium]** `crates/imgcore-plugin/src/host_api.rs:113` #161 确认未修复：host_free_aligned 为显式 no-op（注释自认 'No-op in SP1'），插件经 alloc_aligned 分配的内存必然泄漏
- **[medium]** `crates/imgcore-plugin/src/manifest.rs:45` #164 确认未修复：entry_point 解析后从不使用，loader 不调用注册符号，provides 无消费，lifecycle call_init/call_fini/call_configure 零生产调用
- **[medium]** `crates/imgcore-plugin/src/permissions.rs:139` #165 确认未修复：权限模型零强制——check() 与 make_host_api 仅有测试调用，HostApiV1.permissions 无任何生产场景消费
- **[low]** `crates/imgcore-plugin/src/host_api.rs:113` host_free_aligned 为 no-op（插件内存泄漏容忍），属审计 7 条计划性跳过之一的 SP1 声明设计，非静默降级但有真实泄漏行为

#### B8（1 条）

- **[low]** `crates/imgcore-io/src/readers/standard.rs:105` #153 EXIF 写入修复仅半程落地：写端已按 bag 嵌入 EXIF（standard/heif writer），但 JPEG/PNG/TIFF 读端只填 orientation 不填 exif.tags，解码→编码往返仍丢 Make/Model 等文本标签

#### B9（2 条）

- **[low]** `crates/imgcore-thumb/src/generate.rs:112` 审计 #175 声称 fixed 实为部分修复：decode_image 注释自认「image 0.25 未提供 JPEG scale-down 解码 API…故为全尺寸解码」，仅把阻塞放入 spawn_blocking；每张缩略图首次生成仍全尺寸解码（50MP 图开销显著）且逐像素 u8→f32 
- **[low]** `crates/imgcore-thumb/src/generate.rs:63` 磁盘缓存键控仅 file_id+size，out_path.exists() 即命中不校验源文件 mtime/内容——外部工具编辑后重新导入同一路径（files_add 幂等返回既有条目）缩略图永远显示旧版本，无任何刷新路径（仅手动 removeThumbnailEntry 可破）

#### C2（5 条）

- **[low]** `frontend/e2e/specs/cycle-3-library.spec.ts:43` 元数据链路 e2e 覆盖近乎为零：仅断言 infoPanel 可见，EXIF 字段值/直方图 canvas 内容/星级色标写入-重载恢复均无 e2e 断言，持久化只靠后端单测与 mock 化前端单测
- **[low]** `frontend/e2e/specs/02-file-filmstrip.spec.ts:14` e2e 「verify thumbnail appears」仅断言 image-card 计数（expectCountOf 1）不断言缩略图 img 真实渲染/加载成功——即使缩略图链路完全断裂（Skeleton 永存）测试仍绿；契约回归依赖 imgcore-tui/tests/thumbnails
- **[low]** `frontend/e2e/specs/cycle-3-library.spec.ts:19` 分组链路 e2e 仅断言 chips/加号可见（T2），无创建→chip 出现→过滤联动→rename/delete 流程；ImageList 分组过滤无单测、store 的 rename/remove/setColor/addFilesToGroup 动作无测试——F14 仅测纯逻辑辅助函数，全链
- **[low]** `frontend/e2e/specs/03-pipeline.spec.ts:1` 预设 UI 按钮（save-preset-button/load-preset-button）无任何 e2e 覆盖：03-pipeline.spec.ts 无 preset 交互，10-backend-real CP10 仅经 __TAURI_INTERNALS__ 直呼后端绕过 UI 层，UI→s
- **[low]** `frontend/e2e/specs/gui-v2.spec.ts:46` 设置链路 e2e 仅覆盖对话框打开与 tab 可见性，无任何保存→重启恢复→字段生效断言，持久化闭环（#55 修复）无回归测试保护

#### C3（4 条）

- **[low]** `docs/plugin/architecture.md:14` #163 仅 manifest.md 加横幅部分处理；architecture.md/index.md/tutorial.md 仍描述'启动时自动扫描插件目录'等不存在行为，无现状标注
- **[low]** `crates/imgcore-io/src/metadata/iptc.rs:5` read_iptc 恒返回空 IptcData 的真 stub，注释声明 'For SP2, provide a stub'；全仓无任何调用方且前端无 IPTC 消费，属死代码 stub
- **[low]** `crates/imgcore-color/src/gamut.rs:4` apply_gamut_mapping 为纯 no-op（四个 intent 分支全部空注释），若未来 ICC 工作流接线将静默失效；当前无调用方
- **[low]** `docs/api/commands.md:2126` commands.md 与真实后端 6 处契约漂移：files_histogram '固定 256 忽略参数'/preview_request '忽略 pipeline_id'/pipeline_logs '占位恒空'/batch_cancel·pause·resume '忽略 batchId'/s

#### Cargo.lock（1 条）

- **[low]** `fuzz/Cargo.lock:1` #225 修复未提交：fuzz/Cargo.lock 工作树改动（49+/33-）仍在 git status 未跟踪提交状态，HEAD 处锁文件过期

#### F1（5 条）

- **[high]** `frontend/src/stores/useOverrideStore.ts:1` 四级覆盖系统（All/Template/Group/Image + setOverrideV2/activeLevel/Overrides 继承链）被整体删除而非接线：#19/#230 标 fixed 实为删死代码，SP4 设计 spec 第七部分要求的功能（层级切换、继承、表达式、多选覆盖）全部未
- **[medium]** `frontend/src/components/panel/ControlPanel.tsx:74` 切换文件时覆盖仅 store/dot 归属正确，有效值与后端预览不随图片切换：node.params 节点级共享，A 图覆盖值写穿后端后 B 图（无覆盖）面板显示与预览均沿用 A 的写穿值，B 的基础值无法呈现，来回编辑后面板显示值与预览分歧
- **[low]** `frontend/src/components/common/OverrideDot.tsx:29` OverrideDot 非三态：设计 spec 标注『三态 inherited(空心)/override(黄)/expression(紫) ✅ 已确认』，实现仅 active 布尔且只在 override 态渲染，expression 态不可达（ControlPanel.getOverrideMod
- **[low]** `frontend/src/stores/useOverrideStore.ts:47` 死代码：getOverrideDiff/clearAllOverrides/removeOverride 无任何生产消费者（仅单测调用），clearOverrides 也仅 Reset 按钮一处调用
- **[low]** `frontend/src/stores/useOverrideStore.ts:59` clearAllOverrides/getOverrideDiff 无任何引用（生产+测试+e2e 均零调用点）

#### F2（6 条）

- **[medium]** `frontend/src/components/pipeline/PipelineToolbar.tsx:168` pipeline_execute 在 UI 无任何触发入口：工具栏无 Execute 按钮、无快捷键、无自动联动，唯一触发路径是 e2e 的 window.__stores 钩子（e2e/actions/pipeline.ts:261-276），真实用户无法执行管线
- **[medium]** `frontend/src/components/pipeline/PipelineEditor.tsx:179` 删除节点走 V1 纯前端 removeNode，不调后端 pipeline_remove_node（该命令+API wrapper 零调用死代码），后端残留节点导致重启复活、Ctrl+S 前执行用含已删节点的图
- **[low]** `frontend/src/components/pipeline/DagNode.tsx:95` node_states 渲染为死状态：DagNode 状态点读 node.state（line93-95），但前端 store 从不写 node.state、后端 pipeline_status 不返回 node_states（F11 已确认），节点状态点恒 idle 灰色
- **[low]** `frontend/src/components/pipeline/PipelineToolbar.tsx:64` Validate 按钮丢弃返回结果：handleValidate 调用 validate() 不消费返回值，ValidationResult（valid/issues）无任何 UI 展示，用户点击后无反馈
- **[low]** `frontend/src/components/pipeline/PipelineEditor.tsx:282` pipeline_execute 无任何 UI 入口（Develop 视图无 Render/Execute 按钮、快捷键未绑），仅 e2e 测试经 window.__stores 钩子驱动——配合参数编辑后预览不刷新，用户无法从 UI 看到管线渲染输出
- **[low]** `frontend/src/api/pipeline.ts:29` pipeline_copy_node 前端声明返回 PipelineNode（含 id/type/data），后端实际返回 CopiedNodeData{op_id,params,label,enabled,position}——类型谎言且剪贴板写入后无任何 paste 消费方，复制功能端到端无效

#### F2/F9（17 条）

- **[high]** `frontend/src/stores/usePipelineStore.ts:517` setNodeParams 防抖 flush 后仅在 fileId && pipelineId 均非空时才 triggerPreview，而 pipelineId 唯一非 null 赋值点是 loadPipeline（usePipelineStore.ts:367）——新建管线（默认场景）参数修改后
- **[high]** `frontend/src/stores/usePipelineStore.ts:517` preview_request 触发被 pipelineId 非空守卫阻断：pipelineId 仅由 loadPipeline（加载 preset）赋值（line 367），默认 active_pipeline 工作流（loadGraph 启动路径不设 pipelineId）下参数变更永不发起预览
- **[high]** `frontend/src/stores/usePipelineStore.ts:516` preset 流程下预览渲染陈旧图：参数编辑经 pipeline_set_params 只写入 active_pipeline（pipeline.rs:618-643），而 triggerPreview 把 presetId 作为 pipeline_id 传给后端 → resolve_preview
- **[medium]** `frontend/src/stores/usePipelineStore.ts:358` loadPipeline 载入预设后仅 set nodes/edges，不触发 previewApi.request 也不 clearPreview，同文件场景下预览区继续显示旧管线的渲染结果，与画布不同步
- **[medium]** `frontend/src/stores/usePipelineStore.ts:517` 参数编辑防抖 flush 后 triggerPreview 被 `if (fileId && pipelineId)` 拦截——pipelineId 仅 loadPipeline 赋值（setPipelineId 零调用），恒 null，参数编辑后预览永不刷新
- **[medium]** `frontend/src/stores/usePipelineStore.ts:408` 复制链路断：copyNode 把 CopiedNodeData 写入 clipboard 后全仓无任何读取方（无 Ctrl+V/paste 入口），复制结果无处消费；返回类型声明 PipelineNode 与后端 CopiedNodeData（无 id）不符
- **[medium]** `frontend/src/stores/usePipelineStore.ts:610` preview_updated 的 error/done 状态转换不做 image_id 校验：仅 image_url 应用受守卫（line 605），'error' 分支无条件置 pipelineState='error'。默认流程（无 preset 不触发请求、不取消在途渲染）下 execute
- **[medium]** `frontend/src/stores/usePipelineStore.ts:507` smart_debounce_ms 保存后从未被消费：预览防抖硬编码 50ms，对话框 General 'Debounce (ms)' 与 Backend 'Smart debounce' 两个控件改值（同时写 debounceMs/smartDebounceMs）对实际防抖零效果
- **[medium]** `frontend/src/stores/usePipelineStore.ts:166` loadPipeline 后 pipelineId 固定为 preset id，triggerPreview/selectFile/startBatchV2 把 preset id 传给后端按 preset 图渲染，参数编辑只改 active_pipeline，预览与批处理静默使用过期图
- **[low]** `frontend/src/stores/usePipelineStore.ts:560` pipeline_status/getStatus 与 pipeline_logs/getLogs 无任何 UI 消费方（仅单元测试透传 mock）：前端管线状态显示由 preview_updated 事件驱动的本地 pipelineState 承担，后端 status 的 running 态/ex
- **[low]** `frontend/src/stores/usePipelineStore.ts:358` loadPipeline 成功后不调 markClean：此前 isDirty=true（有未保存修改）时载入预设后 UI 持续显示 Unsaved 指示，而后端 pipeline_load 已 dirty+save 持久化新图，UI 状态与磁盘脱节
- **[low]** `frontend/src/stores/usePipelineStore.ts:581` moveNode 只更新前端本地 position，不同步后端——未按 Ctrl+S 直接退出后节点位置回退（auto-save 保存的是后端旧位置）
- **[low]** `frontend/src/stores/usePipelineStore.ts:40` executionProgress 死状态：声明并初始化为 null（line 299），全前端无任何写入/读取点，渲染进度从未展示
- **[low]** `frontend/src/stores/usePipelineStore.ts:40` executionProgress 死状态：初始 null 后永不写入（无 setter 路径）、无生产读者、无测试引用
- **[low]** `frontend/src/stores/usePipelineStore.ts:527` getNodeParams 全链死代码：store action→pipelineApi.getParams(:36)→pipeline_get_params 命令，生产与测试均零调用点
- **[low]** `frontend/src/stores/usePipelineStore.ts:405` copyNode/clipboard 仅单测引用（stores.test.tsx:599-619）；clipboard 生产侧写≠读——无粘贴 UI 消费该字段
- **[low]** `frontend/src/stores/usePipelineStore.ts:560` getStatus/getLogs 无生产调用点（仅 stores.test.tsx:834/867 单测直接调用），pipeline_status/pipeline_logs 后端命令前端不可达

#### F3（3 条）

- **[low]** `frontend/src/utils/schemaToWidget.ts:1` 生产死代码：仅被 frontend/src/__tests__/components/ParamRowInteger.test.tsx 导入，真实参数面板走 usePluginStore 的 convertOperatorSchemaToParamSchemas；本 diff 仍修改了该文件（+12
- **[low]** `frontend/src/types/operator.ts:7` OperatorDescriptor 前端必填字段 name/params/inputPorts/outputPorts 后端 operators_list 永不返回（实际仅 id/display_name/description/category/icon/color/tags/version/i
- **[low]** `frontend/src/utils/schemaToWidget.ts:17` schemaToWidget 除 schemaToProps（仅测试用）外全部死代码：inferWidgetType/propertyToWidget/schemaToWidgetConfig 及 WidgetProps/WidgetConfig 类型零生产消费

#### F4（5 条）

- **[low]** `frontend/src/components/panel/ParameterPanel.tsx:61` renameNodeV2/getNodeParams 全仓 UI 零调用——pipeline_rename_node 与 pipeline_get_params 命令实现真实但无重命名入口/回读消费，重命名功能 UI 不可达
- **[low]** `frontend/src/api/preview.ts:8` preview_cancel/preview_status 前端零 UI 调用点（仅单测引用）：后端真取消（#72/#116/#122 验收）无前端入口，长渲染无取消按钮无法中止；render_id 返回后被丢弃，前端不跟踪渲染生命周期
- **[low]** `frontend/src/components/plugin-browser/PluginBrowser.tsx:52` PluginBrowser 冠名 PLUGINS 但浏览的是内置算子（operators_list 数据）；MOCK_SCHEMAS 已移除、数据源真实（#1 已落地），残留仅为语义错位
- **[low]** `frontend/src/components/panel/ParameterPanel.tsx:75` 覆盖无任何持久化与后端概念：后端（imgcore-tui/commands 全库）零 override 消费，覆盖仅存内存 zustand store，重启/重载即丢；Apply 按钮仅 setOverrideEnabled(false)，因值已实时写穿节点参数，Apply 无独立提交语义
- **[low]** `frontend/src/api/preview.ts:8` preview_status/preview_cancel/pipeline_status/pipeline_logs/files_read 五个命令前端封装零调用者——后端真实实现（pipeline_logs 已按 execution_id 接线）但前端不消费，preview 取消能力在 UI 中

#### F5（12 条）

- **[medium]** `frontend/src/components/filmstrip/ImageCard.tsx:206` tags 写链路前端不可达：files_set_tags 后端真实实现并持久化（state_test.rs 往返验证），但唯一 UI 入口 'Set Tags' 菜单项 disabled:true，filesApi.setTags 生产零调用，标签仅能展示首个无法编辑
- **[medium]** `frontend/src/components/filmstrip/ImageList.tsx:141` 切换缩略图尺寸后新尺寸不立即拉取：两个 useEffect 同次提交内按声明顺序执行，加载 effect（141 行）先于清旧条目 effect（150 行）运行，此时旧条目未清导致 missingIds 为空不请求，清空后无任何依赖变化再触发，可见区空白最长 30 秒（或直到滚动）；若旧尺寸响应在
- **[medium]** `frontend/src/components/filmstrip/ImageList.tsx:216` 断连恢复重试只 ping+loadFiles，启动初始化中断后 groups/pipeline/settings 永不重载，分组过滤恒空
- **[medium]** `frontend/src/components/filmstrip/ImageCard.tsx:270` 胶片条卡片级覆盖指示点恒不显示：file.has_override 仅存在于前端类型声明，后端 files 命令与 api 层从不产出该字段，条件渲染永不成立
- **[low]** `frontend/src/components/info/HistogramView.tsx:72` 后端 files_histogram 计算的 luminance 通道（Rec.709 加权）在前端完全未被消费，drawHistogram 仅绘制 r/g/b 三通道，luminance 为死数据
- **[low]** `frontend/src/components/filmstrip/ImageCard.tsx:228` img onError→removeThumbnailEntry 清条目并清零失败计数（ImageList 30s 定时器据此绕过 MAX_THUMBNAIL_AUTO_RETRIES=3 退避），磁盘缓存文件存在但损坏/不可加载时形成每 30s 一次的无限重拉循环与 console.warn 噪音
- **[low]** `frontend/src/components/filmstrip/ImageCard.tsx:242` file.image_info/has_override 后端永不提供：卡片尺寸信息永久显示 Loading...，override 圆点永不显示
- **[low]** `frontend/src/components/filmstrip/SortBar.tsx:25` rating 排序在 ImageList 有实现但 SortBar 无该选项（UI 不可达），且工具栏 Sort 按钮只写 V2 状态使 SortBar 方向图标脱同步
- **[low]** `frontend/src/components/filmstrip/EmptyState.tsx:35` FilmstripEmptyState 生产零引用（仅测试用），空态文案承诺 drag files here 但全应用无文件拖拽实现
- **[low]** `frontend/src/stores/useFilmstripStore.ts:245` addFilesToGroup 乐观更新不去重（后端 HashSet 幂等），同一文件重复加入（MultiSelectBar 后 ImageCard 再加）使 GroupChips 计数虚高直至重启
- **[low]** `frontend/src/stores/useFilmstripStore.ts:231` 删除当前激活分组不重置 activeGroupId：ImageList 过滤静默失效（group 找不到时跳过过滤显示全部），ContextBar/GroupChips 无任何高亮，界面呈死状态
- **[low]** `frontend/src/stores/useFilmstripStore.ts:79` V1 死成员残留：setThumbnails/removeThumbnails/setSelectedIds/selectAll/searchQuery/setSearchQuery/thumbnailSize/setThumbnailSize/scrollTop/setScrollTop 均无生产

#### F5/B16（2 条）

- **[medium]** `crates/imgcore-tui/src/commands/groups.rs:101` groups_rename 未做名称校验（F14 只覆盖 create）：API 层可直接持久化空串/纯空白组名，UI 的 prompt 仅挡空串不挡纯空白（"  " 为 truthy），与 create 的 group_name_error 契约不一致
- **[low]** `crates/imgcore-tui/src/commands/groups.rs:129` groups_add_files 存在性校验在 read 锁、写入在 write 锁，两锁之间并发 files_remove 可把校验过的 id 删掉后仍被 insert 持久化（悬垂成员），与本仓库 files.rs:101 注释所警惕的竞态同型

#### F5/F6（3 条）

- **[medium]** `frontend/src/types/image.ts:15` FileEntry 前端类型声明 image_info/name/width/height/format/orientation/thumbnailUrl/has_override 共 7 个后端永不返回的字段——卡片尺寸行恒显 Loading...、OverrideDot 恒不显示
- **[low]** `frontend/src/types/image.ts:73` FileGroup 类型要求 V1 字段 fileIds/createdAt（必填），但后端只返回 file_ids/created_at（serde 默认蛇形）——来自 groupsApi.list 的运行时对象 V1 字段为 undefined，属误导性死类型（当前消费点均用 V2 字段，暂无崩
- **[low]** `frontend/src/types/image.ts:8` FileEntry.mtime 类型注释声称 'epoch milliseconds'，后端 system_time_ts 实际返回秒（as_secs）——仅用于排序比较（ImageList.tsx:111）无功能影响，注释与实现不符

#### F6（14 条）

- **[medium]** `frontend/src/api/settings.ts:116` memory_budget_mb 契约不匹配：后端 Settings/SettingsPatch 无此字段，toBackend 发送被 serde 静默丢弃，toFrontend 恒回退 4096，对话框 Memory Budget 控件（SettingsDialog.tsx:368）保存零效果且重
- **[medium]** `frontend/src/api/settings.ts:105` merge 语义无法清空可选字段：default_output_dir/plugin_directory 清空时 toBackend 发 null，后端 merge 将 null 视为未提供而跳过，已设置的值无法清除（Reset to Defaults 同样失效）
- **[medium]** `frontend/src/api/settings.ts:103` settings_set 合并语义冲突：前端 toBackend 把空串映射为 null 意图清除，后端 Settings::merge 把 null 当'未提供'保留现值——清空 default_output_dir/plugin_directory 静默无效，读回旧值
- **[medium]** `frontend/src/api/system.ts:14` systemApi.diagnostics/systemApi.geocode 零生产与测试调用点，system_diagnostics/system_geocode 命令（已实装真实 geocode provider，audit #71 属实）前端永不可达
- **[low]** `frontend/src/api/events.ts:41` thumbnail_ready 事件前端监听接线完整但后端零发射端，onThumbnailReady 路径是死代码
- **[low]** `frontend/src/api/batch.ts:17` batch_params 命令前端零调用点（死 API）：上次批次的生效参数永不恢复，页面重开/重启后 UI 参数重置为默认值
- **[low]** `frontend/src/api/batch.ts:15` batch_retry 前端声明返回 void，后端实际返回新 batch_id（Uuid）：retryItems 拿不到重试批次标识（当前无消费，不影响功能）
- **[low]** `crates/imgcore-tui/src/commands/presets.rs:64` presets_save 覆盖更新已有 id 时直接 `*p = preset.clone()` 不维护 metadata.updated_at，时间戳契约依赖调用方；且 presets_save/presets_get/presets_list 前端零 UI 调用点（#336 完整预设 UI 遗留
- **[low]** `frontend/src/api/system.ts:15` systemApi.geocode 全前端零调用点（无 UI/无 store/无测试）——后端 system_geocode 真实实现（#71 修复落地）但前端 dead code；设置页仅有 gpsProvider/gpsApiKeys 配置输入（SettingsDialog.tsx:396,55
- **[low]** `frontend/src/api/system.ts:14` systemApi.diagnostics 前端零调用点——后端 system_diagnostics 真实（system.rs:84-109，recent_logs=log_buffer.recent(50)），#52 形状契约已对（types/api.ts:105-112 与 log_buffe
- **[low]** `frontend/src/components/log/LogView.tsx:105` 自动滚动 effect 依赖 filteredLogs（每次 render 新数组引用）→ 每次渲染强制 scrollTop=scrollHeight，#8 冻结修复引入副作用：过滤模式（level/source 非 all）下用户向上翻阅历史日志时，任何 re-render（新日志/其余 stor
- **[low]** `frontend/src/api/events.ts:29` setupEventListeners 无 catch 且 useAppEvents 未 await/未捕获——非 Tauri 环境（浏览器直开 vite dev）下 api.listen reject 产生 unhandled promise rejection，且监听注册失败后无重试/恢复路径（
- **[low]** `frontend/src/api/batch.ts:16` batch_retry 前端声明 invoke<void> 并丢弃返回值，后端实际返回新批次 Uuid——重试后前端无法跟踪/轮询新批次（commands.md:2035 已自认此差距）
- **[low]** `frontend/src/api/batch.ts:15` batch_retry 前端声明 invoke<void>，后端实际返回 Uuid，TS 契约不符（返回值被忽略，运行不坏）

#### F6/F10（3 条）

- **[medium]** `frontend/src/App.tsx:205` 5s 自动重连成功（pingBackend 置 connected）后不重拉 files/systemInfo/graph/settings，后端恢复后图库保持空或旧快照的死状态
- **[low]** `frontend/src/App.tsx:162` 快捷键残留 stub：Ctrl+O（加载预设）handler 仅 console.warn TODO、Ctrl+Y（redo）未绑定（仅 Ctrl+Shift+Z）——#53/#54 修复后仍未完整落地
- **[low]** `frontend/src/App.tsx:157` Ctrl+L 自动布局 / Ctrl+O 加载预设快捷键为 TODO stub（handler 仅 console.warn 不执行任何功能），已按文档声明但用户按键无反应

#### F9（8 条）

- **[medium]** `frontend/src/stores/useAppStore.ts:207` selectRange 基于未排序的原始 files 数组计算范围，与屏幕显示的排序顺序不一致，shift 范围选择会选错文件
- **[medium]** `frontend/src/stores/useAppStore.ts:116` loadFiles 把 groups 写入零消费者的 useAppStore.groups（死状态），而 useFilmstripStore.groups 从不随 loadFiles/state_changed 刷新——文件删除后（后端 library.remove_file 已清理组内成员）前端组
- **[medium]** `frontend/src/stores/useAppStore.ts:251` loadSystemInfo 仅 App.tsx:119 启动时调用一次且失败静默吞错（catch 空），5s ping 循环不刷新 → RAM 显示为启动快照，启动时后端未就绪则永久 '—'
- **[low]** `frontend/src/types/api.ts:75` PreviewStatusResponse.state 联合类型缺 'cancelled'：后端 preview_cancel 置 'cancelled'（preview.rs:158），TS 类型仅 'idle'|'rendering'|'done'|'error'，契约不一致（当前因 statu
- **[low]** `frontend/src/stores/useAppStore.ts:242` backendStatus 类型含 'connecting' 但无任何 setter 设置该值（初始即 'disconnected'），StatusBar.tsx:108,111 与 ImageList.tsx:200-209 的 connecting 分支为不可达死代码
- **[low]** `frontend/src/types/api.ts:75` PreviewStatusResponse.state 联合类型缺 'cancelled'——后端 preview_cancel 会把条目标注 state='cancelled'（preview.rs:158），类型无法表达；因 preview_status 无调用者，当前无运行时影响
- **[low]** `frontend/src/stores/useAppStore.ts:62` V1 死成员：toggleMode/setActiveFileId 仅测试引用、lastSaveTimestamp/setLastSaveTimestamp 全零引用；groups 写≠读（loadFiles:146 写入，ContextBar/ImageCard/MultiSelectBar 均已
- **[low]** `frontend/src/stores/usePluginStore.ts:48` V1 死成员：categories/setCategories/allOperators/setAllOperators/filteredOperators/setIsLoading 无任何引用；categoryDefs 写≠读（loadCategories:110 写入，全仓无读者）

#### LogMonitor.ts（1 条）

- **[low]** `frontend/e2e/monitors/LogMonitor.ts:26` invoke_error_expected 豁免码为死约定：无任何源头发射该码（ApiClient 发射 invoke_error），LogMonitor 与 session afterEach 的 code 级豁免永不生效，实际仅靠 __EXPECT_ERRORS 全局标志

#### Modal.tsx（1 条）

- **[low]** `frontend/src/components/shared/Modal.tsx:33` Modal 与 SidebarHeader 两个组件零导入（本变更未触碰的既有死组件，残留于组件树）

#### P0-A/B13（4 条）

- **[high]** `crates/imgcore-tui/src/commands/files.rs:543` files_set_rating 双字段全量覆盖 + RatingEditor 部分字段提交的契约不匹配：未评分文件设色标发送 rating=0 被 invalid_rating 拒绝；点击星级时未传 colorLabel 导致已设色标被覆盖为 None 丢失
- **[medium]** `crates/imgcore-tui/src/commands/files.rs:552` files_set_rating 对缺失的 color_label 一律置 None——前端胶片条星级快捷评分（ImageCard 不传 colorLabel）会静默清空经 RatingEditor 设置的色标
- **[low]** `crates/imgcore-tui/src/commands/files.rs:639` files_open_dialog 循环内 add_path_to_library 用 ? 提前返回：任一路径失败时已入库条目只改内存不落盘也不返回，UI 与后端内存状态脱节
- **[low]** `crates/imgcore-tui/src/commands/files.rs:91` 重启后后端恢复的 active_file_id 前端永不读取，且 Escape 清空选择不同步后端，前后端活动文件状态可长期不一致

#### P0-C/B16（2 条）

- **[medium]** `crates/imgcore-tui/src/commands/preview.rs:49` 载入预设后（pipelineId=preset_id）参数修改走 setNodeParams→triggerPreview 把 preset_id 传给 preview_request，后端 resolve_preview_pipeline(Some(pid)) 返回 preset 图快照——不含 
- **[medium]** `crates/imgcore-tui/src/commands/preview.rs:79` 新 preview_request 静默取消在途 pipeline_execute：preview_start_render→supersede_current_render 读 pipeline_state.execution_id 置位其取消令牌（execute 也注册同一注册表，pipelin

#### check.sh（1 条）

- **[medium]** `scripts/check.sh:33` #221 只修一半：IPC 契约门禁已接线进 check.sh 但任何 .github/workflows 均不调用 check.sh，PR CI 全绿仍可带契约漂移

#### degradation.ts（1 条）

- **[low]** `frontend/e2e/helpers/degradation.ts:11` expectNoSilentDegradation 为死代码且是假绿陷阱：本地 BehaviorMonitor 的 trigger 只置私有标志，不经会话 Watchdog（afterEach 看不到），且全库零调用点

#### index.ts（2 条）

- **[low]** `frontend/src/api/index.ts:1` api barrel 模块零导入（全仓库无 from '../api' 引用），与 api 层其他死导出同属未接线面
- **[low]** `frontend/src/components/widgets/index.ts:1` widgets barrel 零导入（各组件被 ParamRow 直接按文件 import，barrel 本身无消费者）

#### mod.rs（1 条）

- **[low]** `crates/imgcore-tui/src/commands/operators/mod.rs:34` operators_categories 的 7 个分类名/颜色为硬编码字面量（#ef4444 等），与 operators_data.rs 的 color_for 相同值重复定义——ops-sdk 若新增 OpCategory 会静默从 categories 列表消失；另 82 行 'let _ 

#### presets.ts（1 条）

- **[low]** `frontend/src/api/presets.ts:32` presetsApi 整模块死代码：唯一生产引用是 api/index.ts:6 重导出，presetsApi.test.ts 是在测死模块自身；presets_save 无 UI 入口已在 e2e 注释文档化为产品差距

#### release.yml（1 条）

- **[high]** `.github/workflows/release.yml:32` release 工作流 cargo tauri build 步必败：tauri.conf.json 的 beforeBuildCommand="npm run build" 会在应用目录（crates/imgcore-tui，无 package.json）执行，npm ENOENT 导致 relea

#### useBatchStore.ts（1 条）

- **[low]** `frontend/src/stores/useBatchStore.ts:157` clearQueue 无任何引用（生产+测试+e2e 零调用点）

#### useSettingsStore.ts（1 条）

- **[low]** `frontend/src/stores/useSettingsStore.ts:29` activeTab/setActiveTab 死（SettingsDialog:81 用本地 useState tab 而非 store）；isDirty 写≠读（loadSettings/saveSettings/updateSetting 写入，无生产读者，仅测试断言 :963）

